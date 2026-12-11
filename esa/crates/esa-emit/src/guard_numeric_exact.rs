//! Exact guards for settled operands of different native numeric kinds.
use crate::Translator;
use esa_ast::{Code, Node, Ty, Val, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumericKind {
    Integer,
    Float,
}

fn resolved_guard_number(node: &Node, value: &Val) -> Option<NumericKind> {
    // A guard expression can fail even if its eventual result type is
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

impl Translator {
    pub(crate) fn exact_mixed_numeric_guard(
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
        let left = resolved_guard_number(left_node, left)?;
        let right = resolved_guard_number(right_node, right)?;
        (left != right).then_some(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_numeric_proof_does_not_elide_evaluation_or_infer_a_source_kind_from_storage() {
        let make = |code: &str, ty, statik| Val::new(Code::Str(code.into()), ty, statik);
        let variable = Node::Var("N".into());
        let literal = Node::Int(-2);
        assert_eq!(resolved_guard_number(&literal, &make("-2", Ty::I64, Some(Value::Int(-2)))),
                   Some(NumericKind::Integer));
        assert_eq!(resolved_guard_number(&variable, &make("t1", Ty::F64, Some(Value::Float(-2.0)))),
                   Some(NumericKind::Float));
        assert_eq!(resolved_guard_number(&variable, &make("seen(-2)", Ty::I64, Some(Value::Int(-2)))), None);
        assert_eq!(resolved_guard_number(&variable, &make("rec.field", Ty::I64, Some(Value::Int(-2)))), None);
        assert_eq!(resolved_guard_number(&variable, &make("1", Ty::I64, Some(Value::Atom("true".into())))), None);
        assert_eq!(resolved_guard_number(&variable, &make("t1", Ty::I64, None)), None);
        assert_eq!(resolved_guard_number(&variable, &make("2", Ty::F64, Some(Value::Float(2.0)))), None);
        assert_eq!(resolved_guard_number(&literal, &make("-2.0", Ty::F64, Some(Value::Float(-2.0)))), None);
        let computed = Node::UnOp { op: "-".into(), e: Box::new(Node::Int(2)) };
        assert_eq!(resolved_guard_number(&computed, &make("-2", Ty::I64, Some(Value::Int(-2)))), None);
    }
}
