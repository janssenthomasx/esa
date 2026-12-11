//! Admission for the parser's bounded if lowered through ordinary case.
use crate::{expr::VEnv, node_children, Translator};
use esa_ast::guarded_if::integer_if_test;
use esa_ast::{Code, FnInfo, Node, Refusal, Ty, Value};
use std::collections::HashMap;

fn contains_if(node: &Node) -> bool {
    matches!(node, Node::Case { clauses, .. } if clauses.iter().any(|cl| cl.from_if))
        || node_children(node).iter().any(contains_if)
}

impl Translator {
    pub(crate) fn check_if_function_scope(&self) -> Result<(), Refusal> {
        for (key, clauses) in &self.module.funcs {
            if (self.mb_uses || !self.spawn_pids.is_empty() || !self.spawn_map.is_empty()
                || self.funref_only.contains(key)
                || !matches!(self.fn_info(key).kind.as_str(), "main" | "scalar"))
                && clauses.iter().any(|cl| cl.body.iter().any(contains_if))
            {
                return Err(Refusal::new("4008", "if requires an ordinary scalar function or main".into()));
            }
        }
        Ok(())
    }

    pub(crate) fn lower_integer_if_test(
        &mut self, node: &Node, env: &mut VEnv, info: &FnInfo, dual: &HashMap<String, String>,
    ) -> Result<String, Refusal> {
        let invalid = || Refusal::new("4008", "if comparison requires proven integer operands".into());
        let (_, l, r) = integer_if_test(node).ok_or_else(invalid)?;
        if ![l, r].iter().all(|e| self.proven_if_integer(e, env, info)) {
            return Err(invalid());
        }
        // For two settled I64 operands the existing comparison/guard
        // path reads exactly the original values and cannot raise.
        self.lower_guard(node, env, dual)
    }

    fn proven_if_integer(&self, node: &Node, env: &VEnv, info: &FnInfo) -> bool {
        let Node::Var(name) = node else { return matches!(node, Node::Int(_)); };
        let Some(value) = env.get(name) else { return false; };
        let (Ty::I64, Code::Str(code)) = (&value.ty, &value.code) else { return false; };
        // Never read a projection/inline expression or guess from the
        // physical I64 carrier alone (it may be used for atom codes).
        if !(code.parse::<i64>().is_ok() || crate::is_simple_path(code) && !code.contains('.')) {
            return false;
        }
        match &value.statik {
            Some(Value::Int(_)) => true,
            None if info.kind == "scalar" => self.cur_fn.as_ref().is_some_and(|key|
                self.proven_integer_parameter_slot(key, info, node, code)),
            _ => false,
        }
    }
}
