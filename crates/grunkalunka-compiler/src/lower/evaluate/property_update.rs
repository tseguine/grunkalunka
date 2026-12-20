//! Numeric own-data-property writes use saved references and Number snapshots.
use super::numeric_update::{Destination, Update};
use super::*;

pub(super) enum Key<'e, 'a> {
    Literal(Vec<u16>),
    Runtime(&'e Expression<'a>, dictionary::RuntimeKey),
}

pub(super) enum Task<'e, 'a> {
    Receiver {
        update: Update<'e, 'a>,
        key: Key<'e, 'a>,
    },
    Key {
        update: Update<'e, 'a>,
        object: ValueId,
        kind: dictionary::RuntimeKey,
    },
}

impl Lowering<'_, '_> {
    pub(super) fn schedule_property_update<'e, 'a>(
        &self,
        target: &'e SimpleAssignmentTarget<'a>,
        update: Update<'e, 'a>,
        mode: Mode,
        work: &mut Vec<Work<'e, 'a>>,
    ) -> Result<bool, String> {
        let node = update.node;
        let depth = update.depth + 1;
        let (object, key) = match target {
            SimpleAssignmentTarget::StaticMemberExpression(member) if !member.optional => (
                &member.object,
                Key::Literal(member.property.name.encode_utf16().collect()),
            ),
            SimpleAssignmentTarget::ComputedMemberExpression(member) if !member.optional => {
                let key = closures::unwrapped_at(&member.expression, depth)
                    .and_then(|(key, _)| static_keys::literal(key));
                if let Some(key) = key {
                    (&member.object, Key::Literal(key))
                } else if let Some((_, kind)) =
                    self.runtime_member_receiver_with_fallback(member, depth, KeyAccess::Write)
                {
                    (&member.object, Key::Runtime(&member.expression, kind))
                } else {
                    return Ok(false);
                }
            }
            _ => return Ok(false),
        };
        let receiver = self.receiver_type(object, depth);
        if !matches!(receiver, Some(Type::ManagedObject | Type::ManagedArray)) {
            // Keep existing validation/first diagnostics for unsupported writes.
            return Ok(false);
        }
        let array = receiver == Some(Type::ManagedArray);
        let key = match key {
            Key::Literal(key) if array && key.iter().copied().eq("length".encode_utf16()) => {
                return Err(unsupported(node, "array length requires plain assignment"));
            }
            Key::Literal(key) => Key::Literal(managed_member_key(
                node,
                key,
                array,
                self.stored.dictionary(object.node_id()),
            )?),
            key => key,
        };
        if matches!(mode, Mode::Discard) {
            work.push(Work::Forget);
        } else {
            managed::number_consumer(work, node, mode)?;
        }
        work.push(Work::PropertyUpdate(Task::Receiver { update, key }));
        work.push(Work::Eval(
            object,
            depth,
            if array { Mode::Array } else { Mode::Object },
        ));
        Ok(true)
    }

    pub(super) fn resume_property_update<'e, 'a>(
        &mut self,
        task: Task<'e, 'a>,
        regions: &mut Regions,
        values: &mut Vec<Value>,
        work: &mut Vec<Work<'e, 'a>>,
    ) -> Result<(), String> {
        let (update, object, key) = match task {
            Task::Receiver { update, key } => {
                let object = values.pop().expect("numeric write receiver").id();
                match key {
                    Key::Runtime(key, kind) => {
                        let depth = update.depth + 1;
                        work.push(Work::PropertyUpdate(Task::Key {
                            update,
                            object,
                            kind,
                        }));
                        self.schedule_runtime_key(key, depth, kind, work)?;
                        return Ok(());
                    }
                    Key::Literal(key) => (update, object, ir::ManagedKey::Literal(key)),
                }
            }
            Task::Key {
                update,
                object,
                kind,
            } => {
                let key = values.pop().expect("numeric write key").id();
                (update, object, kind.finish(key))
            }
        };
        self.begin_numeric_update(
            update,
            Destination::Property { object, key },
            regions,
            values,
            work,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn static_scalar_updates_include_missing_fields_and_strings() {
        for (body, admitted) in [
            ("const o={n:false};return o.n++;", true),
            ("const o={n:null};return ++o.n;", true),
            ("const o={};return o.n+=b;", true),
            ("const xs=[,];return xs[0]++;", true),
            ("const xs=[false,null];return xs[0]+=b;", true),
            ("const xs=[];return xs[2]|=b;", true),
            ("const o={n:a?false:null};return o.n-=b;", true),
            ("const o={n:false};o.n++;return o.n;", false),
            ("const o={n:false};o.n++;return +o.n;", true),
            ("const o={n:'text'};return o.n++;", true),
            ("const o={n:{}};return o.n-=b;", false),
            ("const o={n:false};return o.n+='text';", false),
            ("const o={};return o.toString++;", false),
            ("const xs=[];return xs.length++;", false),
            ("const xs=[];return xs.map++;", false),
        ] {
            let s = format!("export function run(a,b){{{body}}}");
            for ts in [false, true] {
                let r = crate::compile(&s, ts);
                assert_eq!(r.is_ok(), admitted, "{s}: {:?}", r.err());
            }
        }
    }

    #[test]
    fn dictionary_numeric_updates_preserve_key_and_scalar_checks() {
        for (body, admitted) in [
            (
                "const d=Object.create(null);const k='x';return d[k]++;",
                true,
            ),
            (
                "const d=Object.create(null);const k='x';d.x=false;return ++d[k];",
                true,
            ),
            (
                "const d=Object.create(null);const k='x';d.x=null;return d[k]+=b;",
                true,
            ),
            (
                "const d=Object.create(null);const k='x';d.x=a;return d[k]>>>=b;",
                true,
            ),
            ("const d={x:a};const k='x';return d[k]++;", true),
            ("const o={x:'str'};const k='x';return o[k]++;", true),
            (
                "const o={x:a};const k=b?'x':'constructor';return o[k]++;",
                false,
            ),
            ("const d=[a];const k='0';return d[k]++;", false),
            ("const d=Object.create(null);return d[a]++;", true),
            (
                "const d=Object.create(null);const k='x';d.x='text';return d[k]++;",
                true,
            ),
            (
                "const d=Object.create(null);const k='x';d.x={};return d[k]-=b;",
                false,
            ),
            (
                "const d=Object.create(null);const k='x';d.x=a;return d[k]+='text';",
                false,
            ),
            (
                "const d=Object.create(null);const k='x';d.x=a;return d[k]-=1n;",
                false,
            ),
        ] {
            let s = format!("export function run(a,b){{{body}}}");
            for ts in [false, true] {
                let r = crate::compile(&s, ts);
                assert_eq!(r.is_ok(), admitted, "{s}: {:?}", r.err());
            }
        }
    }

    #[test]
    fn unsigned_numeric_updates_accept_scalar_fields_and_keep_range_checks() {
        for (body, admitted) in [
            ("const xs=[a];return xs[0>>>0]++;", true),
            ("const xs=[a];return --xs[0>>>0];", true),
            ("const xs=[];return xs[a>>>0]++;", true),
            ("const o={0:a};return o[0>>>0]-=b;", true),
            ("const xs=[false,null];return xs[a>>>0]+=b;", true),
            ("const xs=[a];return xs[0>>>0]>>>=b;", true),
            ("const d=Object.create(null);return ++d[a>>>0];", true),
            ("const xs=[a];return xs[a]++;", true),
            ("const xs=[a];return xs[a>>0]++;", true),
            ("const xs=['text'];return xs[0>>>0]++;", true),
            ("const xs=[{}];return xs[0>>>0]-=b;", false),
            ("const xs=[a];return xs[0>>>0]+='text';", false),
            ("const xs=[a];return xs[0>>>0]-=1n;", false),
            ("return a[0>>>0]++;", false),
            (
                "const xs=[a];xs[0>>>0]++;return xs[0].trim().length;",
                false,
            ),
        ] {
            let source = format!("export function run(a,b){{{body}}}");
            for typed in [false, true] {
                let r = crate::compile(&source, typed);
                assert_eq!(r.is_ok(), admitted, "{source}: {:?}", r.err());
            }
        }
        let js = "export function run(a,b){const xs=[a];return xs[0>>>0]-=b;}";
        let ts = "export function run(a:string,b:boolean):never{const xs=[a];return xs[(0>>>0) as never]-=b;}";
        assert_eq!(
            crate::compile(js, false).unwrap().wasm,
            crate::compile(ts, true).unwrap().wasm
        );
    }

    #[test]
    fn member_update_receivers_keep_source_depth_charges() {
        for (wraps, admitted) in [(126, true), (127, false)] {
            let source = format!(
                "export function run(a,b){{const o={{n:a}};return {}o{}.n++;}}",
                "(".repeat(wraps),
                ")".repeat(wraps)
            );
            let result = crate::compile(&source, false);
            assert_eq!(
                result.is_ok(),
                admitted,
                "wraps {wraps}: {:?}",
                result.err()
            );
        }
    }

    #[test]
    fn primitive_property_writes_require_known_kinds_and_keep_result_positions() {
        for (body, admitted) in [
            ("const o={n:a};return o.n++;", true),
            ("const o={n:a};return ++o.n;", true),
            ("const o={n:a};return o.n+=b;", true),
            ("const xs=[a];return xs[0]>>>=b;", true),
            ("const o={n:a};const box={x:o.n++};return box.x+b;", true),
            ("const o={n:a};o.n+=undefined;return o.n;", true),
            ("const o={n:'text'};o.n++;return a;", true),
            ("const o={};o.n++;return a;", true),
            ("const o={n:a};delete o.n;o.n++;return a;", true),
            ("const o={n:a};o.n='text';o.n++;return a;", true),
            ("const o={n:a};return o.n+='text';", false),
            ("const o={n:a};const k='n';return o[k]++;", true),
            ("const xs=[a];return xs.length++;", false),
            ("return a.n++;", false),
        ] {
            let source = format!("export function run(a,b){{{body}}}");
            for typed in [false, true] {
                let result = crate::compile(&source, typed);
                assert_eq!(result.is_ok(), admitted, "{source}: {:?}", result.err());
            }
        }
    }
}

#[cfg(test)]
mod boxed_numeric_property_update_tests {
    #[test]
    fn numeric_updates_accept_boxed_keys_on_null_prototype_dictionaries() {
        for body in [
            "const d=Object.create(null);const k=a?'x':b;return d[k]++;",
            "const d=Object.create(null);const k=a?'x':b;d[k]=a;return ++d[k];",
            "const d=Object.create(null);const k=a?true:'true';d[k]=b;return d[k]-=a;",
            "const d=Object.create(null);const k=a?null:'null';d[k]=b;return d[k]>>>=a;",
            "const d=Object.create(null);const k=a?'x':b;let n=0;d[(n++,k)]=b;const value=(d[(n++,k)]+=a);return n===2?value:-1;",
        ] {
            let source = format!("export function run(a,b){{{body}}}");
            for typed in [false, true] {
                let result = crate::compile(&source, typed);
                assert!(result.is_ok(), "{source}: {:?}", result.err());
            }
        }
    }

    #[test]
    fn boxed_numeric_updates_reject_reference_keys_and_unimplemented_receivers() {
        for body in [
            "const d=Object.create(null);const k=a?{}:b;return d[k]++;",
            "const d=Object.create(null);const k=a?[]:b;return d[k]-=a;",
            "const xs=[a];const k=a?'length':b;return xs[k]++;",
            "const o={x:a};const k=b?'x':'constructor';return o[k]++;",
        ] {
            let source = format!("export function run(a,b){{{body}}}");
            assert!(crate::compile(&source, false).is_err(), "{source}");
        }
    }
}
