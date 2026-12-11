//! Discarded static tuple and proper-list matches with proved scalar ownership.
use crate::{expr::VEnv, node_children, Translator, Writer};
use esa_ast::closed_list::{closed_integer_literal_list, MAX_CLOSED_INTEGER_LIST_NODES};
use esa_ast::{BinSize, Code, Env, FnClause, FnInfo, Node, Refusal, Ty, Val, Value};
use std::collections::{HashMap, HashSet};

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

enum TupleOwner<'a> {
    Literal(i64),
    Existing(&'a str),
    FirstField(&'a Node),
}

#[derive(Default)]
struct TuplePlan<'a> {
    bindings: VEnv,
    first_fields: HashMap<&'a str, &'a Node>,
    checks: Vec<(TupleOwner<'a>, &'a Node)>,
    has_wildcard: bool,
}

fn bare_binding(node: &Node) -> Option<(&str, &Node)> {
    let Node::Match { pat, expr } = node else { return None; };
    let Node::Var(name) = &**pat else { return None; };
    Some((name, expr))
}

fn visit_literal_prefix(
    node: &Node, mentioned: &mut HashSet<String>, barrier: &mut bool, budget: &mut usize,
    top_statement: bool,
) -> Option<()> {
    *budget = (*budget).checked_sub(1)?;
    match node {
        Node::Var(name) | Node::BinSeg { size: BinSize::Var(name), .. } => {
            mentioned.insert(name.clone());
        }
        Node::Match { .. } if !top_statement || bare_binding(node).is_none() => *barrier = true,
        Node::Case { .. } | Node::Begin { .. } | Node::Receive { .. } | Node::Try { .. }
        | Node::Comp { .. } | Node::Fun { .. } | Node::FunRef { .. } | Node::Send { .. }
            => *barrier = true,
        _ => {}
    }
    for child in node_children(node) {
        visit_literal_prefix(&child, mentioned, barrier, budget, false)?;
    }
    Some(())
}

/// Source authority for the exact value of a prebound owner. Do not
/// turn a trace's integer observation into a proof of equality.
fn prior_literal_owners(clause: &FnClause, index: usize) -> Option<HashMap<String, i64>> {
    let mut mentioned = HashSet::new();
    let mut literals = HashMap::new();
    let mut remaining = MAX_PREFIX_NODES;
    for node in clause.args.iter().chain(clause.guard.iter().flatten()) {
        visit_literal_prefix(node, &mut mentioned, &mut false, &mut remaining, false)?;
    }
    for stmt in &clause.body[..index] {
        let binding = bare_binding(stmt);
        let new_literal = binding.and_then(|(name, rhs)| {
            if name == "_" || mentioned.contains(name) { return None; }
            match rhs {
                Node::Int(n) => Some(*n),
                Node::Var(old) => literals.get(old).copied(),
                _ => None,
            }
        });
        let mut barrier = false;
        visit_literal_prefix(stmt, &mut mentioned, &mut barrier, &mut remaining, true)?;
        if barrier {
            literals.clear();
        } else if let Some((name, _)) = binding {
            // A preceding repeat or uncertain match is not a new
            // declaration. Existing lowered code stays untouched.
            literals.remove(name);
            if let Some(n) = new_literal {
                literals.insert(name.to_string(), n);
            }
        }
    }
    Some(literals)
}

fn known_literal_slot(name: &str, env: &VEnv, facts: &HashMap<String, i64>) -> Option<i64> {
    let value = env.get(name)?;
    let (Ty::I64, Code::Str(code)) = (&value.ty, &value.code) else { return None; };
    let n = *facts.get(name)?;
    // This is both a source proof and matching emitted literal;
    // neither the physical i64 type nor statik alone is enough.
    (code.parse::<i64>().ok() == Some(n)).then_some(n)
}

fn literal_field(node: &Node, env: &VEnv, facts: &HashMap<String, i64>) -> Option<i64> {
    match node {
        Node::Int(n) => Some(*n),
        Node::Var(name) => known_literal_slot(name, env, facts),
        _ => None,
    }
}

fn require_equal_i64(want: i64, got: i64, pattern: &str) -> Result<(), Refusal> {
    if want == got {
        Ok(())
    } else {
        Err(Refusal::new(
            "4012",
            format!("proven integer {pattern} mismatch: badmatch emission is outside the supported subset"),
        ))
    }
}

impl TuplePlan<'_> {
    fn prove_equalities(&self, clause: &FnClause, index: usize, env: &VEnv) -> Result<(), Refusal> {
        if self.checks.is_empty() { return Ok(()); }
        let unsupported = || Refusal::new(
            "4012", "ordinary tuple match requires proven equal i64 operands".into(),
        );
        let facts = prior_literal_owners(clause, index).ok_or_else(unsupported)?;
        for (owner, field) in &self.checks {
            let want = match owner {
                TupleOwner::Literal(n) => Some(*n),
                TupleOwner::Existing(name) => known_literal_slot(name, env, &facts),
                TupleOwner::FirstField(first) => {
                    if matches!((first, field), (Node::Var(l), Node::Var(r)) if l == r) {
                        // Both leaves were already checked as reads
                        // of this one settled scalar, without effects.
                        continue;
                    }
                    literal_field(first, env, &facts)
                }
            };
            let (Some(want), Some(got)) = (want, literal_field(field, env, &facts)) else {
                return Err(unsupported());
            };
            require_equal_i64(want, got, "tuple")?;
        }
        Ok(())
    }
}

impl Translator {
    fn plan_static_tuple_fields<'a>(
        &self, pat: &'a Node, rhs: &'a Node, env: &VEnv, info: &FnInfo,
        plan: &mut TuplePlan<'a>, budget: &mut usize,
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
            (Node::Var(_) | Node::Int(_), value) => {
                // Even discarded fields must be effect-free, settled
                // source integers before eliminating this tuple.
                let slot = match value {
                    Node::Int(n) => literal_integer(*n),
                    Node::Var(source) if self.proven_settled_integer(value, env, info) => env.get(source)?.clone(),
                    _ => return None,
                };
                match pat {
                    Node::Int(n) => plan.checks.push((TupleOwner::Literal(*n), value)),
                    Node::Var(name) if name == "_" => plan.has_wildcard = true,
                    Node::Var(name) => {
                        if env.contains_key(name) {
                            plan.checks.push((TupleOwner::Existing(name), value));
                        } else if let Some(first) = plan.first_fields.get(name.as_str()) {
                            plan.checks.push((TupleOwner::FirstField(first), value));
                        } else {
                            plan.first_fields.insert(name, value);
                            plan.bindings.insert(name.clone(), slot);
                        }
                    }
                    _ => unreachable!("only integer literal and variable patterns reach this arm"),
                }
                Some(())
            }
            _ => None,
        }
    }

    fn plan_closed_list_tail(
        &mut self, pats: &[Node], tail: &Node, rhs: &Node, env: &VEnv, plan: &mut VEnv,
        checks: &mut Vec<(i64, i64)>,
    ) -> Option<()> {
        let Node::Var(tail_name) = tail else { return None; };
        let mut budget = MAX_CLOSED_INTEGER_LIST_NODES;
        let values = closed_integer_literal_list(rhs, &mut budget)?;
        let (heads, suffix) = values.split_at_checked(pats.len())?;
        let mut first_heads = HashMap::new();
        for (pat, value) in pats.iter().zip(heads) {
            let Node::Var(name) = pat else { return None; };
            if name == "_" { continue; }
            if let Some(&first) = first_heads.get(name.as_str()) {
                // Compare only fresh head occurrences from this one
                // source literal. Never take an existing owner, or
                // use the trace to read or fold a list element.
                checks.push((first, *value));
            } else {
                plan_fresh(name, literal_integer(*value), env, plan)?;
                first_heads.insert(name.as_str(), *value);
            }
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
    ) -> Result<bool, Refusal> {
        let Some(Node::Match { pat, expr }) = clause.body.get(index) else { return Ok(false); };
        if index + 1 == clause.body.len()
            || !matches!((&**pat, &**expr),
                (Node::Tuple(_), Node::Tuple(_)) | (Node::List { tail: Some(_), .. }, Node::List { .. }))
            || !self.checks_atom_or_float_literal_matches()
            || !matches!(info.kind.as_str(), "main" | "scalar")
            || !self.module.get_func(&info.key).is_some_and(|clauses| clauses.len() == 1)
        {
            return Ok(false);
        }

        let mut plan = TuplePlan::default();
        let mut list_checks = Vec::new();
        let proved = match &**pat {
            Node::Tuple(_) => {
                let mut shape = MAX_SHAPE_NODES;
                self.plan_static_tuple_fields(pat, expr, env, info, &mut plan, &mut shape)
            }
            Node::List { items, tail: Some(tail) } =>
                self.plan_closed_list_tail(items, tail, expr, env, &mut plan.bindings, &mut list_checks),
            _ => None,
        };
        if proved.is_none() || (plan.bindings.is_empty() && plan.checks.is_empty() && !plan.has_wildcard) {
            return Ok(false);
        }
        let mut prefix = MAX_PREFIX_NODES;
        if !clause.args.iter().chain(clause.guard.iter().flatten())
            .chain(&clause.body[..index]).all(|node| names_absent(node, &plan.bindings, &mut prefix))
        {
            return Ok(false);
        }
        // No check is acted on until the entire RHS shape and all
        // fresh names are proved. Never overwrite an existing owner.
        plan.prove_equalities(clause, index, env)?;
        for (want, got) in list_checks {
            require_equal_i64(want, got, "list-head")?;
        }
        env.extend(plan.bindings);

        // Keep the existing main test oracle in sync independently.
        // The admitted source expression has only literals and reads.
        if let Some(eval_env) = eval_env {
            if let Ok(value) = self.ev.ev(expr, &mut eval_env.clone()) {
                if let Ok(Some(bindings)) = esa_eval::ev_match(pat, &value, eval_env) {
                    eval_env.extend(bindings);
                }
            }
        }
        Ok(true)
    }

    pub(crate) fn lower_ordinary_scalar_body(
        &mut self, clause: &FnClause, env: &mut VEnv, w: &mut Writer,
        info: &FnInfo, dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        let (last, preceding) = clause.body.split_last().expect("parsed function body cannot be empty");
        for (index, stmt) in preceding.iter().enumerate() {
            if !self.try_static_destructure_stmt(clause, index, env, info, None)? {
                self.lower_stmt(stmt, env, w, info, dual)?;
            }
        }
        self.lower_return(last, env, w, info, dual)
    }
}
