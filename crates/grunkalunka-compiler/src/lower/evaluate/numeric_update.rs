//! Numeric read-modify-write for managed local cells and own properties.
//! Resolve the destination once, snapshot the numeric input, then evaluate
//! the RHS before committing a boxed Number to that same destination.
use super::*;
use oxc_syntax::node::NodeId;

pub(super) enum Destination {
    Local(SlotId),
    Property {
        object: ValueId,
        key: ir::ManagedKey,
    },
}

impl Destination {
    pub(super) fn store(self, value: ValueId) -> Op {
        match self {
            Self::Local(slot) => Op::Store { slot, value },
            Self::Property { object, key } => Op::ManagedSetOwnDynamic { object, key, value },
        }
    }
}

pub(super) struct Update<'e, 'a> {
    pub(super) node: &'e Expression<'a>,
    target: NodeId,
    operator: NumericCompound,
    right: Option<&'e Expression<'a>>,
    postfix: bool,
    pub(super) depth: usize,
}

pub(super) struct Task<'e, 'a> {
    node: &'e Expression<'a>,
    destination: Destination,
    old: ValueId,
    operator: NumericCompound,
    postfix: bool,
}

impl Lowering<'_, '_> {
    pub(super) fn schedule_numeric_update<'e, 'a>(
        &mut self,
        node: &'e Expression<'a>,
        depth: usize,
        mode: Mode,
        regions: &mut Regions,
        values: &mut Vec<Value>,
        work: &mut Vec<Work<'e, 'a>>,
    ) -> Result<bool, String> {
        if !matches!(
            mode,
            Mode::Number | Mode::General | Mode::Managed | Mode::Predicate | Mode::Discard
        ) {
            return Ok(false);
        }
        let (target, operator, right, postfix) = match node {
            Expression::UpdateExpression(update) => (
                &update.argument,
                if update.operator == UpdateOperator::Increment {
                    NumericCompound::Binary(Binary::Add)
                } else {
                    NumericCompound::Binary(Binary::Subtract)
                },
                None,
                !update.prefix,
            ),
            Expression::AssignmentExpression(assignment) => {
                let Some(operator) = NumericCompound::from_source(assignment, depth) else {
                    return Ok(false);
                };
                let Some(target) = assignment.left.as_simple_assignment_target() else {
                    return Ok(false);
                };
                (target, operator, Some(&assignment.right), false)
            }
            _ => return Ok(false),
        };
        let identifier = target_identifier(target, depth)?;
        let id = identifier.map_or_else(|| target.node_id(), |name| name.node_id());
        // ++ always increments numerically. A real += with a possible String
        // belongs to scalar addition, even when consumed in a numeric context.
        if !self.stored.scalar_string_operand(id)
            || (right.is_some() && operator.is_addition() && !self.stored.number(node.node_id()))
        {
            return Ok(false);
        }
        let update = Update {
            node,
            target: id,
            operator,
            right,
            postfix,
            depth: depth + 1,
        };
        let Some(identifier) = identifier else {
            return self.schedule_property_update(target, update, mode, work);
        };
        let binding = numeric_binding(identifier, self.semantic, &self.bindings)?;
        let slot = binding.slot;
        if self.slots[slot.0].ty != Type::ManagedValue {
            return Ok(false);
        }
        if !binding.mutable {
            return Err(unsupported(
                node,
                if right.is_some() {
                    "assignment to a const binding is not admitted"
                } else {
                    "update to a const binding is not admitted"
                },
            ));
        }

        if matches!(mode, Mode::Discard) {
            work.push(Work::Forget);
        } else {
            managed::number_consumer(work, node, mode)?;
        }

        self.begin_numeric_update(update, Destination::Local(slot), regions, values, work);
        Ok(true)
    }

    pub(super) fn load_update_target(
        &mut self,
        node: &Expression<'_>,
        destination: &Destination,
        region: &mut Region,
    ) -> ValueId {
        let result = self.value(Type::ManagedValue);
        let read = match destination {
            Destination::Local(slot) => Op::Load {
                result,
                slot: *slot,
            },
            Destination::Property { object, key } => match key {
                ir::ManagedKey::Literal(name) if self.values[object.0] == Type::ManagedArray => {
                    Op::ManagedArrayGetOwn {
                        result,
                        array: *object,
                        key: name.clone(),
                    }
                }
                ir::ManagedKey::Literal(name) => Op::ManagedGetOwn {
                    result,
                    object: *object,
                    key: name.clone(),
                },
                _ => Op::ManagedGetOwnDynamic {
                    result,
                    object: *object,
                    key: key.clone(),
                },
            },
        };
        Self::push(region, node, read);
        result
    }

    pub(super) fn begin_numeric_update<'e, 'a>(
        &mut self,
        update: Update<'e, 'a>,
        destination: Destination,
        regions: &mut Regions,
        values: &mut Vec<Value>,
        work: &mut Vec<Work<'e, 'a>>,
    ) {
        let Update {
            node,
            target,
            operator,
            right,
            postfix,
            depth,
        } = update;
        let input = self.load_update_target(node, &destination, regions.current());
        let old = self.value(Type::Number);
        if self.stored.may_be_string(target) {
            Self::push(
                regions.current(),
                node,
                Op::ManagedScalarNumber { result: old, input },
            );
        } else if self.stored.number(target) {
            Self::push(
                regions.current(),
                node,
                Op::ManagedToNumber { result: old, input },
            );
        } else {
            let primitive = self.value(Type::General);
            Self::push(
                regions.current(),
                node,
                Op::ManagedToPrimitive {
                    result: primitive,
                    input,
                },
            );
            Self::push(
                regions.current(),
                node,
                Op::NumberFromGeneral {
                    result: old,
                    input: primitive,
                },
            );
        }
        work.push(Work::NumericUpdate(Task {
            node,
            destination,
            old,
            operator,
            postfix,
        }));
        if let Some(right) = right {
            work.push(Work::Eval(
                right,
                depth,
                if operator.is_addition() {
                    Mode::Arithmetic
                } else {
                    Mode::Numeric
                },
            ));
        } else {
            let one = self.value(Type::Number);
            Self::push(
                regions.current(),
                node,
                Op::Constant {
                    result: one,
                    value: 1.0,
                },
            );
            values.push(Value::Number(one));
        }
    }

    pub(super) fn resume_numeric_update(
        &mut self,
        task: Task<'_, '_>,
        regions: &mut Regions,
        values: &mut Vec<Value>,
    ) {
        let right = values.pop().expect("numeric update right").number();
        let result =
            self.emit_compound(task.node, regions.current(), task.operator, task.old, right);
        let primitive = self.value(Type::General);
        Self::push(
            regions.current(),
            task.node,
            Op::Pack {
                result: primitive,
                input: result,
            },
        );
        let value = self.value(Type::ManagedValue);
        Self::push(
            regions.current(),
            task.node,
            Op::ManagedPrimitive {
                result: value,
                input: primitive,
            },
        );
        Self::push(regions.current(), task.node, task.destination.store(value));
        values.push(Value::Number(if task.postfix { task.old } else { result }));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn boxed_local_updates_accept_scalars_and_respect_mutability() {
        for (body, admitted) in [
            ("let [x]=[a];return x++;", true),
            ("let {x}={x:a};return ++x;", true),
            ("let [x]=[a];return x+=b;", true),
            ("let {x}={x:a};x>>>=b;return x;", true),
            ("let [x]=[a];const old=x--;return old+x;", true),
            ("for(let x of [a])return x++;return b;", true),
            ("for(let [x] of [[a]])return ++x;return b;", true),
            ("let [x]=['text'];return x++;", true),
            ("let {x}={};return ++x;", true),
            ("let [x]=[a?'text':b];return x+=b;", false),
            ("let [x]=[a];return x+='text';", false),
            ("const [x]=[a];return x++;", false),
            ("const {x}={x:a};return x+=b;", false),
        ] {
            let source = format!("export function run(a,b){{{body}}}");
            for typed in [false, true] {
                let result = crate::compile(&source, typed);
                assert_eq!(result.is_ok(), admitted, "{source}: {:?}", result.err());
            }
        }
    }
}
