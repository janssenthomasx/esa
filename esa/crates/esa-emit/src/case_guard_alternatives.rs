//! Source proof for the bounded, exhaustive ordinary case alternative form.
use crate::node_children;
use esa_ast::guarded_if::integer_if_test;
use esa_ast::{BinSize, CaseClause, Module, Node, Refusal};
use std::collections::HashSet;

const MAX_CASE_CLAUSES: usize = 8;
const MAX_CASE_GUARD_TESTS: usize = 64;

fn refuse(reason: &str) -> Refusal {
    Refusal::new("4008", format!("case guard alternatives {reason}"))
}

fn marked_case(node: &Node) -> Option<(&Node, &[CaseClause])> {
    match node {
        Node::Case { expr, clauses } if clauses.iter().any(|cl| cl.integer_case_guards) =>
            Some((expr, clauses)),
        _ => None,
    }
}

fn contains_marked_case(node: &Node) -> bool {
    marked_case(node).is_some() || node_children(node).iter().any(contains_marked_case)
}

fn remember_names(node: &Node, used: &mut HashSet<String>) {
    if let Node::Var(name) | Node::BinSeg { size: BinSize::Var(name), .. } = node {
        used.insert(name.clone());
    }
    for child in node_children(node) {
        remember_names(&child, used);
    }
}

fn source_integer(node: &Node, settled: &HashSet<String>, binder: Option<&str>) -> bool {
    match node {
        Node::Int(n) => *n != i64::MIN,
        Node::Var(name) => settled.contains(name) || binder == Some(name.as_str()),
        _ => false,
    }
}

fn integer_test(
    test: &Node, settled: &HashSet<String>, binder: Option<&str>, slots: &mut usize,
) -> bool {
    if let Node::BinOp { op, l, r } = test {
        if matches!(op.as_str(), "andalso" | "orelse") {
            return integer_test(l, settled, binder, slots) && integer_test(r, settled, binder, slots);
        }
    }
    let Some(left) = slots.checked_sub(1) else { return false; };
    *slots = left;
    integer_if_test(test).is_some_and(|(_, l, r)|
        source_integer(l, settled, binder) && source_integer(r, settled, binder))
}

fn check_case(
    result: &str, expr: &Node, clauses: &[CaseClause], used: &HashSet<String>, settled: &HashSet<String>,
) -> Result<(), Refusal> {
    if result == "_" || used.contains(result) {
        return Err(refuse("require a fresh simple result binding"));
    }
    if !source_integer(expr, settled, None) {
        return Err(refuse("require an integer literal or earlier literal-backed scrutinee"));
    }
    if clauses.len() > MAX_CASE_CLAUSES || !clauses.last().is_some_and(|cl|
        cl.guard.is_none() && matches!(&cl.pat, Node::Var(name) if name == "_"))
    {
        return Err(refuse("require a bounded clause chain with a final unguarded wildcard"));
    }
    let mut slots = MAX_CASE_GUARD_TESTS;
    for cl in clauses {
        let binder = match &cl.pat {
            Node::Int(n) if *n != i64::MIN => None,
            Node::Var(name) if name == "_" => None,
            Node::Var(name) if name != result && !used.contains(name) => Some(name.as_str()),
            _ => return Err(refuse("require fresh simple variable, integer, or wildcard patterns")),
        };
        if !cl.guard.iter().flatten().all(|test| integer_test(test, settled, binder, &mut slots)) {
            return Err(refuse("require proved integer operands in every clause"));
        }
        if !matches!(cl.body.as_slice(), [value] if source_integer(value, settled, binder)) {
            return Err(refuse("require one direct integer result per clause"));
        }
    }
    Ok(())
}

pub(crate) fn check_source(module: &Module) -> Result<(), Refusal> {
    for (key, clauses) in &module.funcs {
        let ordinary_main = key.0 == "main" && key.1 == 0
            && clauses.len() == 1 && clauses[0].guard.is_none();
        for clause in clauses {
            if clause.args.iter().chain(clause.guard.iter().flatten()).any(contains_marked_case) {
                return Err(refuse("require a direct main/0 result binding"));
            }
            let mut used = HashSet::new();
            let mut settled = HashSet::new();
            for stmt in &clause.body {
                let binding = match stmt {
                    Node::Match { pat, expr } => match &**pat {
                        Node::Var(name) => Some((name, &**expr)),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some((name, expr, branches)) = binding.and_then(|(name, expr)|
                    marked_case(expr).map(|(scr, branches)| (name, scr, branches)))
                {
                    if !ordinary_main {
                        return Err(refuse("require a direct main/0 result binding"));
                    }
                    check_case(name, expr, branches, &used, &settled)?;
                } else if contains_marked_case(stmt) {
                    return Err(refuse("require a direct main/0 result binding"));
                }
                if ordinary_main {
                    // Only a fresh sequential source declaration can
                    // prove the type; no evaluator samples or control
                    // flow bindings enter this proof. Keep earlier
                    // occurrence checks so case captures cannot look
                    // like freshly introduced pattern variables.
                    if let Some((name, expr)) = binding {
                        if name != "_" && !used.contains(name) && source_integer(expr, &settled, None) {
                            settled.insert(name.clone());
                        } else {
                            settled.remove(name);
                        }
                    }
                    remember_names(stmt, &mut used);
                }
            }
        }
    }
    Ok(())
}
