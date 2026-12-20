//! Private function values carry a table index and an environment address or GC edge.
//! Calls use (environment, typed argument frame) and a verified logical result.
use super::*;

pub(super) const FRAME_ALLOCATOR: &str = r#"(func $closure_frame (param $bytes i32) (result i32) (local $old i32) (local $end i32)
  local.get $bytes i32.const 1048576 i32.gt_u if unreachable end
  local.get $bytes i32.const 15 i32.and if unreachable end
  global.get $cell_top local.tee $old local.get $bytes i32.add local.tee $end
  i32.const 1048576 i32.gt_u if unreachable end
  local.get $end memory.size i32.const 16 i32.shl i32.gt_u
  if
    local.get $end i32.const 65535 i32.add i32.const 16 i32.shr_u
    memory.size i32.sub memory.grow i32.const -1 i32.eq if unreachable end
  end
  local.get $end global.set $cell_top
  local.get $old)
"#;

pub(super) fn table(
    module: &ir::Module,
    outlined: bool,
    starters: bool,
    gc: bool,
    function_index_offset: usize,
    fallible: bool,
) -> String {
    let suffix = sync_calls::suffix(fallible);
    let params = if gc {
        "(ref null $gc_frame) (ref null $gc_frame)"
    } else {
        "i32 i32"
    };
    let mut output = format!(
        "(type $closure (func (param {params}) (result {}{suffix})))\n(table {} funcref)\n",
        layout::value(Type::Number).wat,
        module.functions.len()
    );
    if module
        .functions
        .iter()
        .any(|function| matches!(function.return_type, Type::Closure(_)))
    {
        writeln!(
            output,
            "(type $closure_pair (func (param {params}) (result {}{suffix})))",
            layout::closure_value(Type::Closure(0), gc).wat
        )
        .unwrap();
    }
    if module.functions.iter().any(|function| {
        matches!(
            function.return_type,
            Type::General | Type::AsyncValue | Type::FulfilledPromise | Type::SettledPromise
        ) && ir::closure_environment(function).is_some()
    }) {
        writeln!(
            output,
            "(type $closure_general (func (param {params}) (result {}{suffix})))",
            layout::value(Type::General).wat
        )
        .unwrap();
    }
    if module
        .functions
        .iter()
        .any(|f| f.return_type == Type::Promise || (starters && ir::is_async_closure(f)))
    {
        writeln!(
            output,
            "(type $closure_promise (func (param {params}) (result i32{suffix})))"
        )
        .unwrap();
    }
    if gc
        && module
            .functions
            .iter()
            .any(|f| ir::closure_environment(f).is_some() && f.return_type.is_managed())
    {
        // eqref avoids a forward reference into managed.wat's later type group.
        writeln!(
            output,
            "(type $closure_managed (func (param {params}) (result (ref null eq){suffix})))"
        )
        .unwrap();
    }
    for (i, function) in module.functions.iter().enumerate() {
        if ir::closure_environment(function).is_some() {
            let target = if outlined {
                format!("$closure_body{i}")
            } else {
                (i + function_index_offset).to_string()
            };
            // FunctionId remains the logical table slot in numeric pairs and
            // GC function objects. Only its target is a core function index.
            writeln!(output, "(elem (i32.const {i}) func {target})").unwrap();
        }
    }
    output
}

pub(super) fn temporary(function: &Function, offset: usize, starts: bool) -> Option<usize> {
    ir::any_operation(&function.body, &mut |op| {
        matches!(op, Op::MakeClosure { .. } | Op::ClosureCall { .. })
            || (starts && matches!(op, Op::StartAsyncClosure { .. }))
    })
    .then_some(offset)
}

impl Emitter<'_> {
    pub(super) fn init_environment(&mut self) {
        if self.gc_closures {
            self.init_gc_environment();
            return;
        }
        if let Some(captures) = ir::closure_environment(self.function) {
            let mut offset = 0;
            for parameter in 0..self.function.parameter_count {
                let ty = self.function.slots[parameter].ty;
                let local = self.slot_offsets[parameter];
                for (index, part) in layout::value(ty).parts.iter().enumerate() {
                    writeln!(
                        self.output,
                        "local.get 1\n{}.load offset={}\nlocal.set {}",
                        part.lane.wat(),
                        offset + part.byte_offset,
                        local + index
                    )
                    .unwrap();
                }
                offset += layout::argument_bytes(ty);
            }
            for (index, slot) in captures.iter().enumerate() {
                writeln!(
                    self.output,
                    "local.get 0\ni32.load offset={}\nlocal.set {}",
                    index * 4,
                    self.cell_offsets[slot.0].expect("imported capture pointer")
                )
                .unwrap();
            }
        }
    }

    fn frame(&mut self, bytes: usize) -> usize {
        let temp = self.arena_temp.expect("closure frame local");
        let aligned = bytes.max(16).div_ceil(16) * 16;
        writeln!(
            self.output,
            "i32.const {aligned}\ncall $closure_frame\nlocal.set {temp}"
        )
        .unwrap();
        temp
    }

    pub(super) fn make_closure(
        &mut self,
        result: ValueId,
        function: ir::FunctionId,
        captures: &[ir::SlotId],
    ) {
        if self.gc_closures {
            self.make_gc_closure(result, function, captures);
            return;
        }
        let temp = self.frame(captures.len() * 4);
        for (index, slot) in captures.iter().enumerate() {
            writeln!(
                self.output,
                "local.get {temp}\nlocal.get {}\ni32.store offset={}",
                self.cell_offsets[slot.0].expect("captured source cell"),
                index * 4
            )
            .unwrap();
        }
        writeln!(self.output, "i32.const {}\nlocal.get {temp}", function.0).unwrap();
        self.set(result);
    }

    pub(super) fn call_closure(&mut self, result: ValueId, callee: ValueId, arguments: &[ValueId]) {
        if self.gc_closures {
            self.call_gc_closure(result, callee, arguments);
            return;
        }
        let bytes = arguments
            .iter()
            .map(|value| layout::argument_bytes(self.function.values[value.0]))
            .sum();
        let temp = self.frame(bytes);
        let mut offset = 0;
        for value in arguments {
            let local = self.value_offsets[value.0];
            let ty = self.function.values[value.0];
            self.store_memory(temp, local, ty, offset, true);
            offset += layout::argument_bytes(ty);
        }
        let signature = match self.function.values[result.0] {
            Type::Closure(_) => "$closure_pair",
            Type::Promise => "$closure_promise",
            Type::General | Type::AsyncValue | Type::FulfilledPromise | Type::SettledPromise => {
                "$closure_general"
            }
            _ => "$closure",
        };
        let callee = self.value_offsets[callee.0];
        if let Some(boundary) = &self.call_boundary {
            self.output.push_str(&boundary.spill);
        }
        writeln!(
            self.output,
            "local.get {}\nlocal.get {temp}\nlocal.get {callee}\ncall_indirect (type {signature})",
            callee + 1
        )
        .unwrap();
        if let Some(boundary) = &self.call_boundary {
            self.output.push_str(&boundary.restore);
        }
        if self.sync_calls.indirect {
            self.check_call_completion();
        }
        self.set(result);
    }
}
