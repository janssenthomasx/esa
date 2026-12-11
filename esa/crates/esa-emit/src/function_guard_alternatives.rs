//! Source and scalar-slot admission for ordinary function guard groups.
use crate::Translator;
use esa_ast::guarded_if::integer_if_test;
use esa_ast::{FnClause, FnKey, Module, Node, Refusal, Ty};
use std::collections::HashSet;

const MAX_ARITY: usize = 4;
const MAX_CLAUSES: usize = 8;
const MAX_SOURCE_NODES: usize = 2048;
const MAX_SOURCE_DEPTH: usize = 64;

fn refuse(reason: &str) -> Refusal {
    Refusal::new("4008", format!("function guard alternatives {reason}"))
}

fn marked(clauses: &[FnClause]) -> bool {
    clauses.iter().any(|clause| clause.integer_guard_alternatives)
}

fn source_int(node: &Node, names: &HashSet<&str>) -> bool {
    match node {
        Node::Int(n) => *n != i64::MIN,
        Node::Var(name) => names.contains(name.as_str()),
        _ => false,
    }
}

fn check_test(node: &Node, names: &HashSet<&str>) -> bool {
    if let Node::BinOp { op, l, r } = node {
        if matches!(op.as_str(), "andalso" | "orelse") {
            return check_test(l, names) && check_test(r, names);
        }
    }
    integer_if_test(node).is_some_and(|(_, l, r)| source_int(l, names) && source_int(r, names))
}

fn ordinary_print(node: &Node, names: &HashSet<&str>) -> bool {
    matches!(node, Node::Call { module: Some(module), name, args }
        if module == "io" && name == "format" && matches!(args.as_slice(),
            [Node::Str(_), Node::List { items, tail: None }]
                if items.iter().all(|arg| source_int(arg, names))))
}

fn check_clause(key: &FnKey, clause: &FnClause) -> Result<(), Refusal> {
    let mut names = HashSet::new();
    let mut lowered_names = HashSet::new();
    if clause.name != key.0 || clause.args.len() != key.1 {
        return Err(refuse("require a single ordinary clause arity"));
    }
    for pat in &clause.args {
        match pat {
            Node::Int(n) if *n != i64::MIN => {}
            Node::Var(name) if name == "_" => {}
            Node::Var(name) if names.insert(name.as_str())
                && lowered_names.insert(name.to_ascii_lowercase()) => {}
            _ => return Err(refuse("require distinct simple integer clause patterns")),
        }
    }
    if let Some(tests) = &clause.guard {
        if !clause.integer_guard_alternatives {
            return Err(refuse("do not combine with legacy single guards in the same function"));
        }
        if !tests.iter().all(|test| check_test(test, &names)) {
            return Err(refuse("must compare integer literals or the clause's own integer parameters"));
        }
    }
    // The guarded function's body cannot call itself or any other
    // helper, capture a value, or change its ABI. Retain only ordinary
    // existing print statements before an immediate integer result.
    if !clause.body.split_last().is_some_and(|(value, effects)|
        source_int(value, &names) && effects.iter().all(|stmt| ordinary_print(stmt, &names)))
    {
        return Err(refuse("require nonrecursive scalar bodies with a direct integer result"));
    }
    Ok(())
}

fn check_call_sites(
    node: &Node, keys: &[&FnKey], module_name: Option<&str>, budget: &mut usize, depth: usize,
) -> Result<(), Refusal> {
    if depth == MAX_SOURCE_DEPTH {
        return Err(refuse("exceed the supported source proof depth"));
    }
    *budget = (*budget).checked_sub(1).ok_or_else(|| refuse("exceed the supported source proof budget"))?;
    let mut child = |node: &Node| check_call_sites(node, keys, module_name, budget, depth + 1);
    match node {
        Node::Call { module, name, args } => {
            let is_marked = keys.iter().any(|(n, a)| n == name && *a == args.len());
            if matches!(name.as_str(), "apply" | "spawn" | "spawn_link" | "spawn_monitor" | "spawn_opt")
                || (module.is_none() && name.starts_with(|c: char| c.is_ascii_uppercase() || c == '_'))
                || (is_marked && module.is_some() && module.as_deref() == module_name)
            {
                return Err(refuse("require ordinary direct local integer calls"));
            }
            if is_marked && module.is_none()
                && !args.iter().all(|arg| matches!(arg, Node::Int(n) if *n != i64::MIN))
            {
                return Err(refuse("require i64 literal arguments at every direct call site"));
            }
            for arg in args { child(arg)?; }
        }
        Node::UnOp { e, .. } => child(e)?,
        Node::BinOp { l, r, .. } => { child(l)?; child(r)?; }
        Node::Match { pat, expr } => { child(pat)?; child(expr)?; }
        Node::Tuple(items) | Node::Begin { body: items } => {
            for item in items { child(item)?; }
        }
        Node::List { items, tail } => {
            for item in items { child(item)?; }
            if let Some(tail) = tail { child(tail)?; }
        }
        Node::Case { expr, clauses } => {
            child(expr)?;
            for cl in clauses {
                child(&cl.pat)?;
                for t in cl.guard.iter().flatten().chain(&cl.body) { child(t)?; }
            }
        }
        Node::Int(_) | Node::Var(_) | Node::Float(_) | Node::Atom(_) | Node::Str(_) => {}
        // Reject any call-bearing AST shape not handled above instead
        // of using a favorable trace to prove a private entry site.
        _ => return Err(refuse("require direct ordinary scalar call sites without captures or mailbox forms")),
    }
    Ok(())
}

pub(crate) fn check_function_guard_source(module: &Module) -> Result<(), Refusal> {
    let keys: Vec<&FnKey> = module.funcs.iter().filter(|(_, clauses)| marked(clauses)).map(|(key, _)| key).collect();
    if keys.is_empty() { return Ok(()); }
    for (key, clauses) in module.funcs.iter().filter(|(_, clauses)| marked(clauses)) {
        if module.has_opaque_attributes || key.0 == "main"
            || module.exports.iter().any(|(name, arity)| name == &key.0 && *arity == key.1 as i64)
            || module.funcs.iter().filter(|(other, _)| other.0 == key.0).count() != 1
            || !(1..=MAX_ARITY).contains(&key.1) || clauses.len() > MAX_CLAUSES
        {
            return Err(refuse("require an ordinary private local function"));
        }
        for cl in clauses { check_clause(key, cl)?; }
        if !clauses.last().is_some_and(|cl| cl.guard.is_none()
            && cl.args.iter().all(|pat| matches!(pat, Node::Var(_))))
        {
            return Err(refuse("require a final unguarded catch-all clause"));
        }
    }
    // Verify each possible source entry, including calls not exercised
    // by the tracer. This happens before constant evaluation.
    let mut budget = MAX_SOURCE_NODES;
    for (_, clauses) in &module.funcs {
        for cl in clauses {
            for node in cl.args.iter().chain(cl.guard.iter().flatten()).chain(&cl.body) {
                check_call_sites(node, &keys, module.name.as_deref(), &mut budget, 0)?;
            }
        }
    }
    Ok(())
}

impl Translator {
    pub(crate) fn check_function_guard_layout(&self) -> Result<(), Refusal> {
        for (key, _) in self.module.funcs.iter().filter(|(_, clauses)| marked(clauses)) {
            let info = self.fn_info(key);
            let traced_int = self.trace_get(key).is_some_and(|trace|
                trace.args.len() == key.1 && trace.args.iter().all(|t| *t == Ty::I64));
            if self.mb_uses || !self.spawn_map.is_empty() || !self.spawn_pids.is_empty()
                || self.funref_only.contains(key) || info.kind != "scalar"
                || info.param_types.len() != key.1 || info.param_types.iter().any(|t| *t != Ty::I64)
                || info.ret_type != Some(Ty::I64) || !traced_int
            {
                return Err(refuse("require the existing ordinary scalar integer parameter and result layout"));
            }
            let names = self.sla_param_names(key, info);
            if names.iter().collect::<HashSet<_>>().len() != key.1 {
                return Err(refuse("require distinct native integer parameter slots"));
            }
        }
        Ok(())
    }
}
