//! Ordinary signed integer bnot using the existing scalar arithmetic.
use crate::{expr::VEnv, Translator, Writer};
use esa_ast::{Code, Node, Refusal, Ty, Val, Value};

const MAX_COMPLEMENT_OPERATORS: usize = 64;

impl Translator {
    pub(crate) fn lower_integer_complement(
        &mut self,
        mut operand: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let unsupported = || Refusal::new(
            "4012", "bnot requires a literal or a proven settled integer operand".to_string(),
        );
        if self.lowering_guard || self.mb_uses || !self.spawn_pids.is_empty()
            || !self.spawn_map.is_empty()
        {
            return Err(unsupported());
        }
        let key = self.cur_fn.as_ref().ok_or_else(unsupported)?;
        let info = self.fns.iter().find_map(|(k, info)| (k == key).then_some(info))
            .ok_or_else(unsupported)?;
        if !matches!(info.kind.as_str(), "main" | "scalar") || self.funref_only.contains(key) {
            return Err(unsupported());
        }

        // Consecutive complements preserve the integer class. Read one
        // proved leaf, not an opaque computation or a replayed call.
        let mut count = 1;
        while let Node::UnOp { op, e } = operand {
            if op != "bnot" {
                break;
            }
            if count == MAX_COMPLEMENT_OPERATORS {
                return Err(Refusal::new(
                    "4012", "bnot expression exceeds the supported unary operator budget".to_string(),
                ));
            }
            operand = e;
            count += 1;
        }
        if !self.proven_settled_integer(operand, env, info) {
            return Err(unsupported());
        }
        let v = self.lower_expr(operand, env, w, atoms, None)?;
        let (Ty::I64, Code::Str(code)) = (&v.ty, &v.code) else {
            return Err(unsupported());
        };
        if count % 2 == 0 {
            return Ok(v);
        }
        let statik = match v.statik {
            Some(Value::Int(n)) => Some(Value::Int(!n)),
            None => None,
            _ => return Err(unsupported()),
        };
        // For every mathematical n in i64, -1 - n also fits i64.
        // Unlike -(n + 1), no intermediate can overflow at MAX.
        Ok(Val::new(Code::Str(format!("((-1) - ({code}))")), Ty::I64, statik))
    }
}
