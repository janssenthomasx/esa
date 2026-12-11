//! Checked unary plus on ordinary integer expressions.
use crate::Translator;
use esa_ast::{Code, FnInfo, FnKey, Node, Refusal, Ty, Val, Value};

/// Only use this proof helper after lowering the expression: all stripped
/// unary operators must have validated their numeric operand already.
pub(crate) fn strip_checked_plus(mut operand: &Node) -> &Node {
    while let Node::UnOp { op, e } = operand {
        if op != "+" {
            break;
        }
        operand = e;
    }
    operand
}

impl Translator {
    pub(crate) fn checked_unary_plus(&self, operand: &Node, value: Val) -> Result<Val, Refusal> {
        let unsupported = || Refusal::new(
            "4012", "nonliteral unary plus requires a proven integer operand".to_string(),
        );
        let Code::Str(code) = &value.code else { return Err(unsupported()); };
        if self.mb_uses || !self.spawn_pids.is_empty() || !self.spawn_map.is_empty() {
            return Err(unsupported());
        }
        let key = self.cur_fn.as_ref().ok_or_else(unsupported)?;
        let info = self.fns.iter().find_map(|(k, info)| (k == key).then_some(info))
            .ok_or_else(unsupported)?;
        if !matches!(info.kind.as_str(), "main" | "scalar") {
            return Err(unsupported());
        }

        if value.ty == Ty::F64 {
            // Finite float literals were normalized in the parser. For
            // nonliteral operands, signed-zero comparisons on BEAM do
            // not always agree with treating unary plus as an identity.
            return Err(Refusal::new(
                "4012", "nonliteral float unary plus is outside the proven subset".to_string(),
            ));
        }
        let proven = match (&value.ty, &value.statik) {
            (Ty::I64, Some(Value::Int(_))) => true,
            (Ty::I64, None) if info.kind == "scalar" => self.is_integer_plus_parameter(
                key, info, strip_checked_plus(operand), code,
            ),
            // Some Erlang atom/layout encodings can use an i64 carrier;
            // a mismatched source fact is not a numeric operand.
            _ => false,
        };
        // Return the original lowered value rather than emitting an
        // addition, cast, replay, or a new statement.
        if proven { Ok(value) } else { Err(unsupported()) }
    }

    fn is_integer_plus_parameter(
        &self, key: &FnKey, info: &FnInfo, operand: &Node, code: &str,
    ) -> bool {
        let (Node::Var(source), Some(trace), Some(clauses)) = (
            operand, self.trace_get(key), self.module.get_func(key),
        ) else {
            return false;
        };
        let names = self.sla_param_names(key, info);
        names.iter().zip(&info.param_types).enumerate().any(|(index, (name, inferred))| {
            name == code && inferred == &Ty::I64 && trace.args.get(index) == Some(&Ty::I64)
                && clauses.iter().any(|cl|
                    matches!(cl.args.get(index), Some(Node::Var(var)) if var == source))
        })
    }
}
