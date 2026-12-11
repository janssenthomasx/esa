//! Eager value-position and/or/xor for ordinary, typed scalar Booleans.
use crate::expr::VEnv;
use crate::{Translator, Writer};
use esa_ast::{Code, Node, Refusal, Ty, Val, Value};

fn scalar_boolean_code(value: &Val) -> Option<&str> {
    let (Ty::Bool, Code::Str(code)) = (&value.ty, &value.code) else { return None; };
    match &value.statik {
        None => Some(code),
        Some(Value::Atom(name)) if name == "true" || name == "false" => Some(code),
        _ => None,
    }
}

impl Translator {
    pub(crate) fn ordinary_strict_boolean_scope(&self) -> bool {
        !self.lowering_guard && !self.mb_uses && self.spawn_pids.is_empty() && self.spawn_map.is_empty()
            && self.cur_fn.as_ref().is_some_and(|key| {
                self.fns.iter().any(|(k, info)| k == key
                    && matches!(info.kind.as_str(), "main" | "scalar"))
            })
    }

    // Some older expression arms report Ty::Bool even when a source
    // short-circuit expression can return a non-Boolean right operand.
    // Also require source evidence, without re-lowering any expression.
    fn source_boolean(&self, node: &Node, env: &VEnv) -> bool {
        match node {
            Node::Atom(name) => name == "true" || name == "false",
            Node::Var(name) => env.get(name).and_then(scalar_boolean_code).is_some(),
            Node::BinOp { op, l, r } => match op.as_str() {
                "==" | "/=" | "=:= " | "=:=" | "=/=" | "=<" | "<" | ">" | ">="
                | "and" | "or" | "xor" => true,
                "andalso" | "orelse" => self.source_boolean(l, env) && self.source_boolean(r, env),
                _ => false,
            },
            Node::UnOp { op, e } if op == "not" => self.source_boolean(e, env),
            Node::Begin { body } => body.last().is_some_and(|last| self.source_boolean(last, env)),
            Node::Match { expr, .. } => self.source_boolean(expr, env),
            Node::Call { module, name, args }
                if (module.is_none() || module.as_deref() == Some("erlang")) && args.len() == 1
                    && matches!(name.as_str(), "is_integer" | "is_float" | "is_number" | "is_list"
                        | "is_tuple" | "is_atom" | "is_function" | "is_map" | "is_binary") => true,
            Node::Call { module: None, name, args } => self.fns.iter().any(|(k, info)|
                &k.0 == name && k.1 == args.len()
                    && info.kind == "scalar" && info.ret_type == Some(Ty::Bool)),
            _ => false,
        }
    }

    fn store_strict_boolean_operand(
        &mut self, node: &Node, env: &mut VEnv, w: &mut Writer, atoms: Option<&[(String, i64)]>,
    ) -> Result<String, Refusal> {
        let value = self.with_eager_value_calls(|tr| tr.lower_expr(node, env, w, atoms, None))?;
        let code = scalar_boolean_code(&value).filter(|_| self.source_boolean(node, env))
            .ok_or_else(|| Refusal::new("4012", "strict Boolean operator requires proven Boolean operands".to_string()))?;
        let slot = self.tmp();
        w.w(&format!("let {slot}: bool = {code};"));
        Ok(slot)
    }

    pub(crate) fn lower_strict_boolean(
        &mut self, op: &str, left: &Node, right: &Node,
        env: &mut VEnv, w: &mut Writer, atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        // Freeze the left before even emitting right preludes. Both
        // slots must be evaluated once even when the left decides the
        // result; only their later, effect-free reads may short-circuit.
        let left = self.store_strict_boolean_operand(left, env, w, atoms)?;
        let right = self.store_strict_boolean_operand(right, env, w, atoms)?;
        let target = match op {
            "and" => "&&",
            "or" => "||",
            "xor" => "!=",
            _ => unreachable!("not a strict Boolean operator"),
        };
        Ok(Val::new(Code::Str(format!("({left} {target} {right})")), Ty::Bool, None))
    }
}
