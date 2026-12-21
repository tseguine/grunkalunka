//! Intrinsic recognition is independent of representation planning.
use super::*;

fn global_value(id: &IdentifierReference<'_>, semantic: &Semantic<'_>) -> bool {
    id.reference_id.get().is_some_and(|r| {
        semantic
            .scoping()
            .get_reference(r)
            .symbol_id()
            .is_none_or(|s| !semantic.scoping().symbol_flags(s).is_value())
    })
}

pub(super) fn instance_test(
    id: &IdentifierReference<'_>,
    semantic: &Semantic<'_>,
) -> Option<ir::ManagedTest> {
    let test = match id.name.as_str() {
        "Array" => ir::ManagedTest::Array,
        "Function" => ir::ManagedTest::Function,
        "Object" => ir::ManagedTest::InheritsObject,
        _ => return None,
    };
    global_value(id, semantic).then_some(test)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ConversionCall {
    NumberTest { test: ir::NumberTest, coerce: bool },
    Number,
    String,
    Boolean,
}

pub(super) fn conversion_call(
    call: &CallExpression<'_>,
    semantic: &Semantic<'_>,
    depth: usize,
) -> Option<ConversionCall> {
    if let Some(name) = global_method(&call.callee, semantic, "Number", depth) {
        let test = match name {
            "isNaN" => ir::NumberTest::NaN,
            "isFinite" => ir::NumberTest::Finite,
            "isInteger" => ir::NumberTest::Integer,
            "isSafeInteger" => ir::NumberTest::SafeInteger,
            _ => return None,
        };
        return Some(ConversionCall::NumberTest {
            test,
            coerce: false,
        });
    }
    let Expression::Identifier(id) = closures::unwrapped(&call.callee, depth)? else {
        return None;
    };
    if call.optional || !global_value(id, semantic) {
        return None;
    }
    match id.name.as_str() {
        "Number" => Some(ConversionCall::Number),
        "isNaN" => Some(ConversionCall::NumberTest {
            test: ir::NumberTest::NaN,
            coerce: true,
        }),
        "isFinite" => Some(ConversionCall::NumberTest {
            test: ir::NumberTest::Finite,
            coerce: true,
        }),
        "String" => Some(ConversionCall::String),
        "Boolean" => Some(ConversionCall::Boolean),
        _ => None,
    }
}

fn array_constructor(callee: &Expression<'_>, semantic: &Semantic<'_>, depth: usize) -> bool {
    matches!(closures::unwrapped(callee,depth),Some(Expression::Identifier(id)) if id.name=="Array" && global_value(id,semantic))
}

pub(super) fn array_constructor_args<'e, 'a>(
    expr: &'e Expression<'a>,
    semantic: &Semantic<'_>,
    depth: usize,
) -> Option<&'e [oxc_ast::ast::Argument<'a>]> {
    match expr {
        Expression::CallExpression(call)
            if !call.optional && array_constructor(&call.callee, semantic, depth + 1) =>
        {
            Some(call.arguments.as_slice())
        }
        Expression::NewExpression(call) if array_constructor(&call.callee, semantic, depth + 1) => {
            Some(call.arguments.as_slice())
        }
        _ => None,
    }
}

pub(super) fn array_site_args<'a>(
    kind: oxc_ast::AstKind<'a>,
    semantic: &Semantic<'_>,
) -> Option<&'a [oxc_ast::ast::Argument<'a>]> {
    match kind {
        oxc_ast::AstKind::CallExpression(call)
            if !call.optional && array_constructor(&call.callee, semantic, 0) =>
        {
            Some(call.arguments.as_slice())
        }
        oxc_ast::AstKind::NewExpression(call) if array_constructor(&call.callee, semantic, 0) => {
            Some(call.arguments.as_slice())
        }
        _ => None,
    }
}

pub(super) fn array_constructor_site(kind: oxc_ast::AstKind<'_>, semantic: &Semantic<'_>) -> bool {
    array_site_args(kind, semantic).is_some()
}

// A non-null assertion can be the last element of an optional chain.
// Instantiation expressions like (Math.abs<T>)(x) also erase at runtime.
fn intrinsic_expression<'e, 'a>(
    mut node: &'e Expression<'a>,
    mut depth: usize,
) -> Option<(&'e Expression<'a>, usize)> {
    use oxc_ast::ast::ChainElement;
    loop {
        (node, depth) = closures::unwrapped_at(node, depth)?;
        node = match node {
            Expression::TSInstantiationExpression(wrapper) => &wrapper.expression,
            Expression::ChainExpression(chain) => match &chain.expression {
                ChainElement::TSNonNullExpression(wrapper) => &wrapper.expression,
                _ => return Some((node, depth)),
            },
            _ => return Some((node, depth)),
        };
        depth += 1;
    }
}

// Only a global value reference and an effect-free literal key can name a
// pristine intrinsic. Optional access to a known global cannot short-circuit.
// Keep the original member and call nodes for all other receivers.
fn global_method<'e>(
    callee: &'e Expression<'_>,
    semantic: &Semantic<'_>,
    owner: &str,
    depth: usize,
) -> Option<&'e str> {
    use oxc_ast::ast::MemberExpression;
    let (callee, depth) = intrinsic_expression(callee, depth)?;
    let member = match callee {
        Expression::ChainExpression(chain) => chain.expression.as_member_expression()?,
        _ => callee.as_member_expression()?,
    };
    let Expression::Identifier(id) = closures::unwrapped(member.object(), depth)? else {
        return None;
    };
    if id.name != owner || !global_value(id, semantic) {
        return None;
    }
    match member {
        MemberExpression::StaticMemberExpression(m) => Some(m.property.name.as_str()),
        MemberExpression::ComputedMemberExpression(m) => {
            match closures::unwrapped(&m.expression, depth)? {
                Expression::StringLiteral(key) => key.value.as_str(),
                Expression::TemplateLiteral(template) if template.expressions.is_empty() => {
                    template.quasis.first()?.value.cooked?.as_str()
                }
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn numeric_constant(
    node: &Expression<'_>,
    semantic: &Semantic<'_>,
    depth: usize,
) -> Option<f64> {
    use std::f64::consts;

    if let Some(key) = global_method(node, semantic, "Math", depth) {
        return Some(match key {
            "E" => consts::E,
            "LN2" => consts::LN_2,
            "LN10" => consts::LN_10,
            "LOG2E" => consts::LOG2_E,
            "LOG10E" => consts::LOG10_E,
            "PI" => consts::PI,
            "SQRT1_2" => consts::FRAC_1_SQRT_2,
            "SQRT2" => consts::SQRT_2,
            _ => return None,
        });
    }
    const MAX_SAFE: f64 = 9_007_199_254_740_991.0;
    Some(match global_method(node, semantic, "Number", depth)? {
        "EPSILON" => f64::EPSILON,
        "MAX_SAFE_INTEGER" => MAX_SAFE,
        "MIN_SAFE_INTEGER" => -MAX_SAFE,
        "MAX_VALUE" => f64::MAX,
        // JavaScript includes subnormals, unlike f64::MIN_POSITIVE.
        "MIN_VALUE" => f64::from_bits(1),
        "NaN" => f64::NAN,
        "NEGATIVE_INFINITY" => f64::NEG_INFINITY,
        "POSITIVE_INFINITY" => f64::INFINITY,
        _ => return None,
    })
}

fn method_name<'e>(
    call: &'e CallExpression<'_>,
    semantic: &Semantic<'_>,
    owner: &str,
) -> Option<&'e str> {
    if call.optional {
        return None;
    }
    global_method(invocation::callee(call), semantic, owner, 0)
}

#[derive(Clone, Copy)]
pub(super) enum MathOp {
    Unary(Unary),
    Fold(Binary, f64),
    Imul,
}

pub(super) fn math_op(
    call: &CallExpression<'_>,
    semantic: &Semantic<'_>,
    depth: usize,
) -> Option<MathOp> {
    // Match the actual reference. Projecting through Function.call/apply here
    // would drop its receiver argument and could lose observable effects.
    let name = global_method(&call.callee, semantic, "Math", depth)?;
    Some(match name {
        "abs" => MathOp::Unary(Unary::Abs),
        "sqrt" => MathOp::Unary(Unary::Sqrt),
        "floor" => MathOp::Unary(Unary::Floor),
        "ceil" => MathOp::Unary(Unary::Ceil),
        "trunc" => MathOp::Unary(Unary::Trunc),
        "round" => MathOp::Unary(Unary::Round),
        "sign" => MathOp::Unary(Unary::Sign),
        "fround" => MathOp::Unary(Unary::Fround),
        "clz32" => MathOp::Unary(Unary::Clz32),
        "min" => MathOp::Fold(Binary::Min, f64::INFINITY),
        "max" => MathOp::Fold(Binary::Max, f64::NEG_INFINITY),
        "imul" => MathOp::Imul,
        _ => return None,
    })
}

pub(super) fn intrinsic_call<'e, 'a>(node: &'e Expression<'a>) -> Option<&'e CallExpression<'a>> {
    use oxc_ast::ast::ChainElement;
    match node {
        Expression::CallExpression(call) => Some(call),
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::CallExpression(call) => Some(call),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn math_call<'e, 'a>(
    node: &'e Expression<'a>,
    semantic: &Semantic<'_>,
    depth: usize,
) -> Option<(&'e CallExpression<'a>, MathOp, usize)> {
    let (node, depth) = intrinsic_expression(node, depth)?;
    let call = intrinsic_call(node)?;
    // Only the supported methods are guaranteed to be present and callable.
    Some((call, math_op(call, semantic, depth)?, depth + 1))
}

pub(super) fn is_method(call: &CallExpression<'_>, semantic: &Semantic<'_>, name: &str) -> bool {
    method_name(call, semantic, "Object") == Some(name)
}

pub(super) fn is_array_test(call: &CallExpression<'_>, semantic: &Semantic<'_>) -> bool {
    method_name(call, semantic, "Array") == Some("isArray")
}

pub(super) fn enumeration(
    call: &CallExpression<'_>,
    semantic: &Semantic<'_>,
) -> Option<ir::OwnEnumeration> {
    match method_name(call, semantic, "Object")? {
        "keys" => Some(ir::OwnEnumeration::Keys),
        "values" => Some(ir::OwnEnumeration::Values),
        "entries" => Some(ir::OwnEnumeration::Entries),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sparse_construction_requires_a_valid_numeric_length() {
        for body in [
            "return new Array(-1).length;",
            "return Array(1.5).length;",
            "return Array(4294967296).length;",
            "return new Array(a as 0).length;",
            "const Array=x=>x;return new Array(0).length;",
            "return Array(...a).length;",
        ] {
            let source = format!("export function run(a,b){{{body}}}");
            assert!(crate::compile(&source, true).is_err(), "{source}");
        }
    }

    #[test]
    fn instanceof_requires_a_resolved_intrinsic_constructor() {
        for source in [
            "export function run(a,b){const Object=x=>x;return {} instanceof Object?1:0;}",
            "export function run(a,b){const Function=x=>x;return (x=>x) instanceof Function?1:0;}",
            "export function run(a,b){const Array=x=>x;return [] instanceof Array?1:0;}",
            "export function run(a,b){const Array=x=>x;return [] instanceof (a?Array:Object)?1:0;}",
            "export function run(a,b){return [] instanceof (a=b,Object.prototype)?1:0;}",
            "export function run(a,b){return [] instanceof Array.prototype?1:0;}",
            "export function run(a,b){Array.prototype={};return [] instanceof Array?1:0;}",
        ] {
            assert!(crate::compile(source, false).is_err(), "{source}");
        }
        let js = "export function run(a,b){const x=a?[b]:{};return x instanceof Array?1:0;}";
        let ts = "type Array=never;export function run(a:string,b:boolean):never{const x=a?[b]:{};return x instanceof (Array as never)?1:0;}";
        assert_eq!(
            crate::compile(js, false).unwrap().wasm,
            crate::compile(ts, true).unwrap().wasm
        );
    }
}
