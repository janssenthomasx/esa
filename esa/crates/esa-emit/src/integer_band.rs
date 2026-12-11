//! A closed scalar lowering for ordinary signed integer band.
use crate::{expr::VEnv, Translator};
use esa_ast::{Code, FnInfo, Node, Refusal, Ty, Val, Value};

const MAX_BAND_PROOF_NODES: usize = 64;

type IntegerOperand = (String, Option<i64>);

fn bit_and(left: IntegerOperand, right: IntegerOperand) -> IntegerOperand {
    // Signed Erlang integers in this I64 subset retain their sign bit.
    // Outside the carrier's 64 bits the infinite sign extension of
    // an AND is exactly the extension of its resulting sign bit.
    (format!("(({}) & ({}))", left.0, right.0), left.1.zip(right.1).map(|(l, r)| l & r))
}

impl Translator {
    pub(crate) fn lower_integer_band(
        &self, left: &Node, right: &Node, env: &VEnv,
    ) -> Result<Val, Refusal> {
        let invalid = || Refusal::new(
            "4012", "band requires two proven settled integer operands".to_string(),
        );
        if self.lowering_guard || self.mb_uses || !self.spawn_pids.is_empty()
            || !self.spawn_map.is_empty()
        {
            return Err(invalid());
        }
        let key = self.cur_fn.as_ref().ok_or_else(invalid)?;
        let info = self.fns.iter().find_map(|(k, info)| (k == key).then_some(info))
            .ok_or_else(invalid)?;
        if !matches!(info.kind.as_str(), "main" | "scalar") || self.funref_only.contains(key) {
            return Err(invalid());
        }

        let mut remaining = MAX_BAND_PROOF_NODES - 1;
        let left = self.band_operand(left, env, info, &mut remaining).ok_or_else(invalid)?;
        let right = self.band_operand(right, env, info, &mut remaining).ok_or_else(invalid)?;
        let (code, known) = bit_and(left, right);
        Ok(Val::new(Code::Str(code), Ty::I64, known.map(Value::Int)))
    }

    fn band_operand(
        &self, node: &Node, env: &VEnv, info: &FnInfo, remaining: &mut usize,
    ) -> Option<IntegerOperand> {
        *remaining = (*remaining).checked_sub(1)?;
        match node {
            Node::Int(n) if *n != i64::MIN => Some((n.to_string(), Some(*n))),
            Node::Var(name) if self.proven_settled_integer(node, env, info) => {
                let val = env.get(name)?;
                let (Ty::I64, Code::Str(code)) = (&val.ty, &val.code) else { return None; };
                let known = match &val.statik {
                    Some(Value::Int(n)) => Some(*n),
                    None => None,
                    _ => return None,
                };
                // Only the existing stored slot is read; no argument
                // expression, call, coercion, or projection is lowered.
                Some((code.clone(), known))
            }
            Node::BinOp { op, l, r } if op == "band" => {
                let left = self.band_operand(l, env, info, remaining)?;
                let right = self.band_operand(r, env, info, remaining)?;
                Some(bit_and(left, right))
            }
            _ => None,
        }
    }
}
