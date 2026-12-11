//! Discarded ordinary tuple matches whose structure and fields are proven in source.
use crate::{expr::VEnv, node_children, Translator, Writer};
use esa_ast::{Code, Env, FnClause, FnInfo, Node, Refusal, Ty, Val, Value};
use std::collections::HashMap;

const MAX_TUPLE_FIELDS: usize = 8;
const MAX_SHAPE_NODES: usize = 64;
const MAX_PREFIX_NODES: usize = 256;

// VEnv alone cannot prove freshness: an older control-flow lowering may
// not export a binding that Erlang exports. Any prior source occurrence
// is grounds to abstain from the new binding-only path.
fn names_absent(node: &Node, plan: &VEnv, budget: &mut usize) -> bool {
    let Some(left) = budget.checked_sub(1) else { return false; };
    *budget = left;
    if matches!(node, Node::Var(name) if plan.contains_key(name)) {
        return false;
    }
    node_children(node).iter().all(|child| names_absent(child, plan, budget))
}

impl Translator {
    fn plan_static_tuple_fields(
        &self, pat: &Node, rhs: &Node, env: &VEnv, info: &FnInfo,
        plan: &mut VEnv, budget: &mut usize,
    ) -> Option<()> {
        *budget = (*budget).checked_sub(1)?;
        match (pat, rhs) {
            (Node::Tuple(pats), Node::Tuple(values))
                if pats.len() == values.len() && pats.len() <= MAX_TUPLE_FIELDS =>
            {
                for (pat, value) in pats.iter().zip(values) {
                    self.plan_static_tuple_fields(pat, value, env, info, plan, budget)?;
                }
                Some(())
            }
            (Node::Var(name), value) => {
                // Even a wildcard requires a proved, effect-free
                // field, so stripping the tuple cannot drop evaluation.
                let slot = match value {
                    Node::Int(n) => Val::new(Code::Str(n.to_string()), Ty::I64, Some(Value::Int(*n))),
                    Node::Var(source) if self.proven_settled_integer(value, env, info) => env.get(source)?.clone(),
                    _ => return None,
                };
                if name != "_" {
                    if env.contains_key(name) || plan.contains_key(name) {
                        return None;
                    }
                    plan.insert(name.clone(), slot);
                }
                Some(())
            }
            _ => None,
        }
    }

    /// Only direct top-level discarded matches enter this path. No
    /// tuple object, ABI, or projection is built. Refusing the proof
    /// leaves the existing statement lowering in control.
    pub(crate) fn try_static_tuple_stmt(
        &mut self, clause: &FnClause, index: usize, env: &mut VEnv, info: &FnInfo,
        eval_env: Option<&mut Env>,
    ) -> bool {
        let Some(Node::Match { pat, expr }) = clause.body.get(index) else { return false; };
        if index + 1 == clause.body.len()
            || !matches!((&**pat, &**expr), (Node::Tuple(_), Node::Tuple(_)))
            || !self.checks_atom_or_float_literal_matches()
            || !matches!(info.kind.as_str(), "main" | "scalar")
            || !self.module.get_func(&info.key).is_some_and(|clauses| clauses.len() == 1)
        {
            return false;
        }

        let mut plan = VEnv::new();
        let mut shape = MAX_SHAPE_NODES;
        if self.plan_static_tuple_fields(pat, expr, env, info, &mut plan, &mut shape).is_none()
            || plan.is_empty()
        {
            return false;
        }
        let mut prefix = MAX_PREFIX_NODES;
        if !clause.args.iter().chain(clause.guard.iter().flatten())
            .chain(&clause.body[..index]).all(|node| names_absent(node, &plan, &mut prefix))
        {
            return false;
        }
        env.extend(plan);

        // Keep the existing main test oracle in sync independently.
        // The admitted source expression has only literals and reads.
        if let Some(eval_env) = eval_env {
            if let Ok(value) = self.ev.ev(expr, &mut eval_env.clone()) {
                if let Ok(Some(bindings)) = esa_eval::ev_match(pat, &value, eval_env) {
                    eval_env.extend(bindings);
                }
            }
        }
        true
    }

    pub(crate) fn lower_ordinary_scalar_body(
        &mut self, clause: &FnClause, env: &mut VEnv, w: &mut Writer,
        info: &FnInfo, dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        let (last, preceding) = clause.body.split_last().expect("parsed function body cannot be empty");
        for (index, stmt) in preceding.iter().enumerate() {
            if !self.try_static_tuple_stmt(clause, index, env, info, None) {
                self.lower_stmt(stmt, env, w, info, dual)?;
            }
        }
        self.lower_return(last, env, w, info, dual)
    }
}
