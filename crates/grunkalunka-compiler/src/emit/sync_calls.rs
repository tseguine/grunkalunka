//! Private direct-emitter call results. The ordinary typed lanes are followed
//! by (tag, payload). -1 means normal, otherwise the pair is a General reason.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Default)]
pub(super) struct Mode<'a> {
    pub direct: &'a [bool],
    pub indirect: bool,
    pub propagate: bool,
}

impl Mode<'_> {
    pub fn has_results(self) -> bool {
        !self.direct.is_empty()
    }
}

pub(super) fn suffix(fallible: bool) -> &'static str {
    if fallible { " i32 f64" } else { "" }
}

#[derive(Default)]
pub(super) struct Plan {
    direct: Vec<bool>,
    pub indirect: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Target {
    Function(usize),
    Signature(usize),
}

impl Plan {
    pub fn mode(&self, index: usize) -> Mode<'_> {
        Mode {
            direct: &self.direct,
            indirect: self.indirect,
            propagate: self.direct.get(index) == Some(&true),
        }
    }

    pub fn analyze(module: &ir::Module) -> Result<Self, String> {
        use Target::*;
        // Only uncovered calls transmit an escape to their caller. Group
        // dynamic targets by verified logical signature, including module
        // adapters, without enumerating every possible caller/callee pair.
        let mut callers = BTreeMap::<Target, Vec<Target>>::new();
        let mut pending = Vec::new();
        for (index, function) in module.functions.iter().enumerate() {
            let signature = |value: ValueId| {
                let Type::Closure(id) = function.values[value.0] else {
                    unreachable!("verified closure value")
                };
                Signature(id)
            };
            let escapes = scan_control(&function.body, true, true, |op, caught| {
                let (from, to) = match op {
                    Op::MakeClosure {
                        result, function, ..
                    }
                    | Op::ModuleClosure { result, function } => {
                        (Function(function.0), signature(*result))
                    }
                    Op::Call { function, .. } if !caught => (Function(function.0), Function(index)),
                    Op::ClosureCall { callee, .. } if !caught => {
                        (signature(*callee), Function(index))
                    }
                    _ => return,
                };
                callers.entry(from).or_default().push(to);
            })?;
            if escapes {
                pending.push(Function(index));
            }
        }
        if pending.is_empty() {
            return Ok(Self::default());
        }
        let mut throwing = BTreeSet::new();
        while let Some(target) = pending.pop() {
            if throwing.insert(target)
                && let Some(edges) = callers.remove(&target)
            {
                pending.extend(edges);
            }
        }
        if throwing.contains(&Function(0)) {
            return Err(crate::unsupported(
                &module.functions[0].body.span,
                "uncaught synchronous throw can escape run",
            ));
        }
        // Indirect calls share physical Wasm signatures across multiple
        // logical types. Keep every table entry compatible in this module.
        let indirect = throwing.iter().any(|target| matches!(target, Signature(_)));
        let direct = module
            .functions
            .iter()
            .enumerate()
            .map(|(index, f)| {
                throwing.contains(&Function(index))
                    || (indirect && ir::closure_environment(f).is_some())
            })
            .collect();
        Ok(Self { direct, indirect })
    }
}

impl Emitter<'_> {
    // The ordinary result stays below the completion suffix on the Wasm
    // stack. Branching discards it before any cast, store or source effect.
    pub(super) fn check_call_completion(&mut self) {
        if self.throw_to.is_none() {
            // Only infallible logical signatures can reach this point.
            self.output
                .push_str("drop\ni32.const -1\ni32.ne\nif unreachable end\n");
            return;
        }
        self.output
            .push_str("local.set $reason_value\nlocal.tee $reason_tag\ni32.const -1\ni32.ne\nif\n");
        self.route_throw("$reason_tag", "$reason_value");
        self.output.push_str("end\n");
    }

    pub(super) fn route_throw(
        &mut self,
        tag: impl std::fmt::Display,
        value: impl std::fmt::Display,
    ) {
        let target = self
            .throw_to
            .expect("verified synchronous throw destination");
        if matches!(target, ThrowTarget::Caller) {
            // The caller ignores the normal lanes on this edge.
            for part in self.value_layout(self.function.return_type).parts {
                self.output.push_str(match part.lane {
                    layout::Lane::I32 => "i32.const 0\n",
                    layout::Lane::F64 => "f64.const 0\n",
                    _ => "ref.null none\n",
                });
            }
        }
        writeln!(self.output, "local.get {tag}").unwrap();
        if matches!(target, ThrowTarget::Settlement(_)) {
            writeln!(
                self.output,
                "i32.const {}\ni32.or",
                layout::SETTLED_REJECTED_BIT
            )
            .unwrap();
        }
        writeln!(self.output, "local.get {value}").unwrap();
        match target {
            ThrowTarget::Caller => self.output.push_str("return\n"),
            ThrowTarget::Settlement(label) => writeln!(self.output, "br $call{label}").unwrap(),
            ThrowTarget::Catch { label, reason } => {
                self.set(reason);
                writeln!(self.output, "br $try_catch{label}").unwrap();
            }
            ThrowTarget::Finally { label, reason } => {
                self.set(reason);
                self.jump_finally(label, FinallyKind::Throw, FinallyStage::Cleanup);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_protected_call_can_close_an_escaping_result_at_the_entry() {
        for source in [
            "function fail(x){if(x)throw x;return 0;}function relay(x){return fail(x);}export function run(a,b){try{return relay(a);}catch(e){return +e;}}",
            "export function run(a,b){let fail=x=>{if(x)throw x;return 0;};try{return fail(a);}catch(e){return +e;}}",
        ] {
            let mut module = crate::lower_source(source, false).unwrap();
            ir::verify_module(&module).unwrap();
            let plan = Plan::analyze(&module).unwrap();
            assert!(!plan.mode(0).propagate);
            assert!(plan.direct.iter().skip(1).all(|flag| *flag));
            assert!(!plan.direct.is_empty());

            // Simulate a missing handler in IR after lowering. No private
            // result suffix may leak through the public entry.
            let entry = &mut module.functions[0].body;
            let Op::TryCatch { mut body, .. } = entry.operations.pop().unwrap().kind else {
                panic!("expected a protected call");
            };
            entry.operations.append(&mut body.operations);
            entry.exit = body.exit;
            assert!(Plan::analyze(&module).is_err());
        }
    }
}
