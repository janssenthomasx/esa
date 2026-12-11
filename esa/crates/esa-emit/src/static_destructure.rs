//! Discarded tuple and proper-list matches with proved fields and fresh owners.
use crate::{expr::VEnv, node_children, Translator, Writer};
use esa_ast::closed_list::{closed_integer_literal_list, MAX_CLOSED_INTEGER_LIST_NODES};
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

fn literal_integer(n: i64) -> Val {
    Val::new(Code::Str(n.to_string()), Ty::I64, Some(Value::Int(n)))
}

fn plan_fresh(name: &str, value: Val, env: &VEnv, plan: &mut VEnv) -> Option<()> {
    if name != "_" {
        if env.contains_key(name) || plan.contains_key(name) {
            return None;
        }
        plan.insert(name.to_string(), value);
    }
    Some(())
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
                    Node::Int(n) => literal_integer(*n),
                    Node::Var(source) if self.proven_settled_integer(value, env, info) => env.get(source)?.clone(),
                    _ => return None,
                };
                plan_fresh(name, slot, env, plan)
            }
            _ => None,
        }
    }

    fn plan_closed_list_tail(
        &mut self, pats: &[Node], tail: &Node, rhs: &Node, env: &VEnv, plan: &mut VEnv,
    ) -> Option<()> {
        let Node::Var(tail_name) = tail else { return None; };
        let mut budget = MAX_CLOSED_INTEGER_LIST_NODES;
        let values = closed_integer_literal_list(rhs, &mut budget)?;
        let (heads, suffix) = values.split_at_checked(pats.len())?;
        for (pat, value) in pats.iter().zip(heads) {
            let Node::Var(name) = pat else { return None; };
            plan_fresh(name, literal_integer(*value), env, plan)?;
        }
        if tail_name == "_" {
            return Some(());
        }

        // The suffix is extracted only from the proven source
        // literals, not from a target pointer, length or runtime list.
        let flat = Node::List {
            items: suffix.iter().copied().map(Node::Int).collect(),
            tail: None,
        };
        let mut scratch = Writer::new();
        let mut empty = VEnv::new();
        let suffix_value = self.lower_list(&flat, &mut empty, &mut scratch, None, None).ok()?;
        let (Ty::List(element, size), Code::Pair(_, length)) = (&suffix_value.ty, &suffix_value.code)
            else { return None; };
        if **element != Ty::I64 || *size != suffix.len() || length.parse::<usize>() != Ok(suffix.len())
            || !scratch.lines.is_empty() || !empty.is_empty()
        {
            return None;
        }
        plan_fresh(tail_name, suffix_value, env, plan)
    }

    /// Only direct top-level discarded matches enter this path. No
    /// tuple object, new ABI, or target projection/slice is built.
    /// Refusing the proof leaves existing statement lowering in control.
    pub(crate) fn try_static_destructure_stmt(
        &mut self, clause: &FnClause, index: usize, env: &mut VEnv, info: &FnInfo,
        eval_env: Option<&mut Env>,
    ) -> bool {
        let Some(Node::Match { pat, expr }) = clause.body.get(index) else { return false; };
        if index + 1 == clause.body.len()
            || !matches!((&**pat, &**expr),
                (Node::Tuple(_), Node::Tuple(_)) | (Node::List { tail: Some(_), .. }, Node::List { .. }))
            || !self.checks_atom_or_float_literal_matches()
            || !matches!(info.kind.as_str(), "main" | "scalar")
            || !self.module.get_func(&info.key).is_some_and(|clauses| clauses.len() == 1)
        {
            return false;
        }

        let mut plan = VEnv::new();
        let proved = match &**pat {
            Node::Tuple(_) => {
                let mut shape = MAX_SHAPE_NODES;
                self.plan_static_tuple_fields(pat, expr, env, info, &mut plan, &mut shape)
            }
            Node::List { items, tail: Some(tail) } =>
                self.plan_closed_list_tail(items, tail, expr, env, &mut plan),
            _ => None,
        };
        if proved.is_none() || plan.is_empty() {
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
            if !self.try_static_destructure_stmt(clause, index, env, info, None) {
                self.lower_stmt(stmt, env, w, info, dual)?;
            }
        }
        self.lower_return(last, env, w, info, dual)
    }
}
