//! Primitive conversions and their argument evaluation on the expression cursor.
use super::*;

pub(super) enum Conversion {
    Scalar { numbers: bool },
    NumberLiteral(Vec<u16>),
}

impl Lowering<'_, '_> {
    fn string_operand(
        &self,
        node: &Expression<'_>,
        depth: usize,
    ) -> Result<(Mode, Option<Conversion>), String> {
        if self.stored.string(node.node_id()) {
            return Ok((Mode::Managed, None));
        }
        if let Some(literal) = closures::unwrapped(node, depth)
            && static_keys::number(literal).is_some()
        {
            let units =
                static_keys::literal(literal).expect("Number literal has a property spelling");
            return Ok((Mode::Number, Some(Conversion::NumberLiteral(units))));
        }
        if self.stored.scalar_string_operand(node.node_id()) {
            let numbers = self.stored.may_be_number(node.node_id());
            return Ok((Mode::Managed, Some(Conversion::Scalar { numbers })));
        }
        Err(unsupported(
            node,
            "String conversion requires a supported primitive value",
        ))
    }

    pub(super) fn schedule_string_operand<'e, 'a>(
        &self,
        node: &'e Expression<'a>,
        depth: usize,
        work: &mut Vec<Work<'e, 'a>>,
    ) -> Result<(), String> {
        let (mode, conversion) = self.string_operand(node, depth)?;
        if let Some(conversion) = conversion {
            work.push(Work::StringOperand(node, conversion));
        }
        work.push(Work::Eval(node, depth, mode));
        Ok(())
    }

    pub(super) fn schedule_conversion_call<'e, 'a>(
        &mut self,
        node: &'e Expression<'a>,
        kind: object_intrinsics::ConversionCall,
        depth: usize,
        regions: &mut Regions,
        values: &mut Vec<Value>,
        work: &mut Vec<Work<'e, 'a>>,
    ) -> Result<(), String> {
        let Expression::CallExpression(call) = node else {
            unreachable!("validated conversion call")
        };
        let arguments = invocation::plain_arguments(&call.arguments);
        if arguments.len() > 1000 {
            return Err(unsupported(
                node,
                "primitive conversion accepts at most 1000 fixed arguments",
            ));
        }
        let mut args = arguments.into_iter();
        let Some(first) = args.next() else {
            match kind {
                object_intrinsics::ConversionCall::Number => {
                    let result = self.value(Type::Number);
                    Self::push(regions.current(), node, Op::Constant { result, value: 0.0 });
                    values.push(Value::Number(result));
                }
                object_intrinsics::ConversionCall::Boolean
                | object_intrinsics::ConversionCall::NumberTest(_) => {
                    let result = self.value(Type::Predicate);
                    Self::push(
                        regions.current(),
                        node,
                        Op::Boolean {
                            result,
                            // An omitted test argument converts undefined to NaN.
                            value: matches!(
                                kind,
                                object_intrinsics::ConversionCall::NumberTest(
                                    object_intrinsics::NumberTest::NaN
                                )
                            ),
                        },
                    );
                    values.push(Value::Predicate(result));
                }
                object_intrinsics::ConversionCall::String => {
                    let result = self.value(Type::ManagedValue);
                    Self::push(
                        regions.current(),
                        node,
                        Op::ManagedString {
                            result,
                            units: Vec::new(),
                        },
                    );
                    values.push(Value::Managed(result));
                }
            }
            return Ok(());
        };
        let first_depth = depth + first.depth + 1;
        let first = first
            .as_expression()
            .ok_or_else(|| unsupported(node, "primitive conversion requires fixed arguments"))?;
        let (mode, conversion) = match kind {
            object_intrinsics::ConversionCall::NumberTest(test) => {
                work.push(Work::NumberTest(node, test));
                (Mode::NumberCall, None)
            }
            object_intrinsics::ConversionCall::Number => (Mode::NumberCall, None),
            object_intrinsics::ConversionCall::String => self.string_operand(first, first_depth)?,
            object_intrinsics::ConversionCall::Boolean => (Mode::Predicate, None),
        };
        if let Some(conversion) = conversion {
            work.push(Work::StringOperand(first, conversion));
        }
        // Keep the first value on the cursor while all remaining arguments run.
        for actual in args.rev() {
            let arg = actual.as_expression().ok_or_else(|| {
                unsupported(node, "primitive conversion requires fixed arguments")
            })?;
            work.push(Work::Eval(arg, depth + actual.depth + 1, Mode::Discard));
        }
        work.push(Work::Eval(first, first_depth, mode));
        Ok(())
    }

    pub(super) fn finish_number_test(
        &mut self,
        node: &Expression<'_>,
        test: object_intrinsics::NumberTest,
        regions: &mut Regions,
        values: &mut Vec<Value>,
    ) {
        let input = values.pop().expect("numeric test operand").number();
        let (operand, operator) = match test {
            object_intrinsics::NumberTest::NaN => (input, Compare::NotEqual),
            object_intrinsics::NumberTest::Finite => {
                // In Wasm, x - x is zero for finite x and NaN for either
                // infinity or NaN. Only NaN compares unequal to itself.
                let difference = self.value(Type::Number);
                Self::push(
                    regions.current(),
                    node,
                    Op::Binary {
                        result: difference,
                        operator: Binary::Subtract,
                        left: input,
                        right: input,
                    },
                );
                (difference, Compare::Equal)
            }
        };
        let result = self.value(Type::Predicate);
        Self::push(
            regions.current(),
            node,
            Op::Compare {
                result,
                operator,
                left: operand,
                right: operand,
            },
        );
        values.push(Value::Predicate(result));
    }

    pub(super) fn finish_string_operand(
        &mut self,
        node: &Expression<'_>,
        conversion: Conversion,
        regions: &mut Regions,
        values: &mut Vec<Value>,
    ) {
        let input = values.pop().expect("String conversion operand").id();
        let result = self.value(Type::ManagedValue);
        Self::push(
            regions.current(),
            node,
            match conversion {
                Conversion::Scalar { numbers } => Op::ManagedScalarString {
                    result,
                    input,
                    numbers,
                },
                Conversion::NumberLiteral(units) => Op::ManagedString { result, units },
            },
        );
        values.push(Value::Managed(result));
    }
}
