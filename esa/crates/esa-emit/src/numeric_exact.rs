//! Exact comparisons of settled operands with proven distinct numeric values.
use crate::Translator;
use esa_ast::{Code, Node, Ty, Val, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumericKind {
    Integer,
    Float,
}

fn settled_number_kind(node: &Node, value: &Val) -> Option<NumericKind> {
    // An expression can fail even if its eventual result type is
    // known. Only an immediate literal or a value already stored in
    // a variable can be omitted when the exact classes differ.
    let Code::Str(code) = &value.code else { return None; };
    let bare = code.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(code);
    let stored = crate::is_simple_path(code) && !code.contains('.')
        && !matches!(code.as_str(), "true" | "false");
    match (node, &value.ty, &value.statik) {
        (Node::Int(_) | Node::Var(_), Ty::I64, Some(Value::Int(_)))
            if stored || bare.parse::<i64>().is_ok() =>
            Some(NumericKind::Integer),
        (Node::Float(_) | Node::Var(_), Ty::F64, Some(Value::Float(f)))
            if f.is_finite() && (stored || (bare.contains(['.', 'e', 'E'])
                && bare.parse::<f64>().is_ok_and(f64::is_finite))) =>
            Some(NumericKind::Float),
        // The physical i64 carrier can also contain an atom code.
        _ => None,
    }
}

fn literal_zero_is_negative(node: &Node, value: &Val) -> Option<bool> {
    // Do not use a variable's trace value to decide its runtime sign.
    // Require the source float literal, its canonical spelling, and the
    // lowered value to agree before omitting the numeric comparison.
    let (Node::Float(source), Ty::F64, Some(Value::Float(known)), Code::Str(code)) =
        (node, &value.ty, &value.statik, &value.code)
    else {
        return None;
    };
    if *source != 0.0 || *known != 0.0 {
        return None;
    }
    let negative = source.is_sign_negative();
    let spelling = if negative { "-0.0" } else { "0.0" };
    (known.is_sign_negative() == negative && code == spelling).then_some(negative)
}

impl Translator {
    pub(crate) fn exact_settled_numeric_comparison(
        &self,
        op: &str,
        left_node: &Node,
        left: &Val,
        right_node: &Node,
        right: &Val,
    ) -> Option<&'static str> {
        let answer = match op {
            "=:=" | "=:= " => "false",
            "=/=" => "true",
            _ => return None,
        };
        if self.mb_uses || !self.spawn_pids.is_empty() || !self.spawn_map.is_empty() {
            return None;
        }
        let key = self.cur_fn.as_ref()?;
        let info = self.fns.iter().find_map(|(k, info)| (k == key).then_some(info))?;
        if !matches!(info.kind.as_str(), "main" | "scalar") {
            return None;
        }
        let left_kind = settled_number_kind(left_node, left)?;
        let right_kind = settled_number_kind(right_node, right)?;
        // OTP exact comparison distinguishes the two float zeros even
        // though the native numeric equality used for loose == does not.
        let differs = left_kind != right_kind
            || (left_kind == NumericKind::Float
                && literal_zero_is_negative(left_node, left)
                    .zip(literal_zero_is_negative(right_node, right))
                    .is_some_and(|(a, b)| a != b));
        differs.then_some(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_zero_needs_consistent_literal_evidence() {
        let lowered = |code: &str, f| Val::new(Code::Str(code.into()), Ty::F64, Some(Value::Float(f)));
        assert_eq!(literal_zero_is_negative(&Node::Float(0.0), &lowered("0.0", 0.0)), Some(false));
        assert_eq!(literal_zero_is_negative(&Node::Float(-0.0), &lowered("-0.0", -0.0)), Some(true));
        assert_eq!(literal_zero_is_negative(&Node::Float(-0.0), &lowered("-0.0", 0.0)), None);
        assert_eq!(literal_zero_is_negative(&Node::Float(-0.0), &lowered("0.0", -0.0)), None);
        assert_eq!(literal_zero_is_negative(&Node::Float(-0.5), &lowered("-0.5", -0.5)), None);
        assert_eq!(literal_zero_is_negative(&Node::Var("Z".into()), &lowered("t1", -0.0)), None);
    }

    #[test]
    fn settled_numeric_proof_does_not_elide_evaluation_or_infer_a_source_kind_from_storage() {
        let make = |code: &str, ty, statik| Val::new(Code::Str(code.into()), ty, statik);
        let variable = Node::Var("N".into());
        let literal = Node::Int(-2);
        assert_eq!(settled_number_kind(&literal, &make("-2", Ty::I64, Some(Value::Int(-2)))),
                   Some(NumericKind::Integer));
        assert_eq!(settled_number_kind(&variable, &make("t1", Ty::F64, Some(Value::Float(-2.0)))),
                   Some(NumericKind::Float));
        assert_eq!(settled_number_kind(&variable, &make("seen(-2)", Ty::I64, Some(Value::Int(-2)))), None);
        assert_eq!(settled_number_kind(&variable, &make("rec.field", Ty::I64, Some(Value::Int(-2)))), None);
        assert_eq!(settled_number_kind(&variable, &make("1", Ty::I64, Some(Value::Atom("true".into())))), None);
        assert_eq!(settled_number_kind(&variable, &make("t1", Ty::I64, None)), None);
        assert_eq!(settled_number_kind(&variable, &make("2", Ty::F64, Some(Value::Float(2.0)))), None);
        assert_eq!(settled_number_kind(&literal, &make("-2.0", Ty::F64, Some(Value::Float(-2.0)))), None);
        let computed = Node::UnOp { op: "-".into(), e: Box::new(Node::Int(2)) };
        assert_eq!(settled_number_kind(&computed, &make("-2", Ty::I64, Some(Value::Int(-2)))), None);
    }
}
