//! Source and scalar-slot admission for ordinary function guard groups.
use crate::{expr::VEnv, Translator};
use esa_ast::guarded_if::integer_if_test;
use esa_ast::{Code, FnClause, FnInfo, FnKey, Module, Node, Refusal, Ty};
use std::collections::HashSet;

const MAX_ARITY: usize = 4;
const MAX_CLAUSES: usize = 8;
const MAX_SINGLE_GUARD_TESTS: usize = 64;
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

fn check_integer_leaf(node: &Node, names: &HashSet<&str>) -> bool {
    integer_if_test(node).is_some_and(|(_, l, r)| source_int(l, names) && source_int(r, names))
}

fn check_test(node: &Node, names: &HashSet<&str>) -> bool {
    if let Node::BinOp { op, l, r } = node {
        if matches!(op.as_str(), "andalso" | "orelse") {
            return check_test(l, names) && check_test(r, names);
        }
    }
    check_integer_leaf(node, names)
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
        if clause.integer_guard_alternatives {
            if !tests.iter().all(|test| check_test(test, &names)) {
                return Err(refuse("must compare integer literals or the clause's own integer parameters"));
            }
        } else if tests.is_empty() || tests.len() > MAX_SINGLE_GUARD_TESTS
            || !tests.iter().all(|test| check_integer_leaf(test, &names))
        {
            // This neighboring guard is its original comma sequence;
            // do not interpret source Boolean joins as synthesized
            // alternative groups or let old guard coercions through.
            return Err(refuse("require bounded simple integer comparisons in neighboring single guards"));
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

#[derive(Default)]
struct SiteFacts<'a> {
    mentioned: HashSet<&'a str>,
    aliases: Vec<&'a str>,
    barrier: bool,
}

struct SourceScan<'a> {
    keys: Vec<&'a FnKey>,
    module_name: Option<&'a str>,
    remaining: usize,
}

impl<'a> SourceScan<'a> {
    fn visit(
        &mut self, node: &'a Node, facts: &mut SiteFacts<'a>, depth: usize, top_statement: bool,
    ) -> Result<(), Refusal> {
        if depth == MAX_SOURCE_DEPTH {
            return Err(refuse("exceed the supported source proof depth"));
        }
        self.remaining = self.remaining.checked_sub(1)
            .ok_or_else(|| refuse("exceed the supported source proof budget"))?;
        match node {
            Node::Call { module, name, args } => {
                let is_marked = self.keys.iter().any(|(n, a)| n == name && *a == args.len());
                if matches!(name.as_str(), "apply" | "spawn" | "spawn_link" | "spawn_monitor" | "spawn_opt")
                    || (module.is_none() && name.starts_with(|c: char| c.is_ascii_uppercase() || c == '_'))
                    || (is_marked && module.is_some() && module.as_deref() == self.module_name)
                {
                    return Err(refuse("require ordinary direct local integer calls"));
                }
                if is_marked && module.is_none() {
                    for arg in args {
                        match arg {
                            Node::Int(n) if *n != i64::MIN => {}
                            Node::Var(name) if name != "_" => facts.aliases.push(name),
                            _ => return Err(refuse("require i64 literal arguments at every direct call site")),
                        }
                    }
                }
                self.children(args, facts, depth)?;
            }
            Node::UnOp { e, .. } => self.visit(e, facts, depth + 1, false)?,
            Node::BinOp { l, r, .. } => {
                self.visit(l, facts, depth + 1, false)?;
                self.visit(r, facts, depth + 1, false)?;
            }
            Node::Match { pat, expr } => {
                // Only a direct expression statement with a bare
                // target can contribute to the sequential proof.
                if !top_statement || !matches!(&**pat, Node::Var(_)) {
                    facts.barrier = true;
                }
                self.visit(pat, facts, depth + 1, false)?;
                self.visit(expr, facts, depth + 1, false)?;
            }
            Node::Tuple(items) => self.children(items, facts, depth)?,
            Node::Begin { body } => {
                facts.barrier = true;
                self.children(body, facts, depth)?;
            }
            Node::List { items, tail } => {
                self.children(items, facts, depth)?;
                if let Some(tail) = tail { self.visit(tail, facts, depth + 1, false)?; }
            }
            Node::Case { expr, clauses } => {
                facts.barrier = true;
                self.visit(expr, facts, depth + 1, false)?;
                for cl in clauses {
                    self.visit(&cl.pat, facts, depth + 1, false)?;
                    for t in cl.guard.iter().flatten().chain(&cl.body) {
                        self.visit(t, facts, depth + 1, false)?;
                    }
                }
            }
            Node::Var(name) => { facts.mentioned.insert(name); }
            Node::Int(_) | Node::Float(_) | Node::Atom(_) | Node::Str(_) => {}
            // Reject any call-bearing AST shape not handled above instead
            // of using a favorable trace to prove a private entry site.
            _ => return Err(refuse("require direct ordinary scalar call sites without captures or mailbox forms")),
        }
        Ok(())
    }

    fn children(&mut self, nodes: &'a [Node], facts: &mut SiteFacts<'a>, depth: usize) -> Result<(), Refusal> {
        for node in nodes { self.visit(node, facts, depth + 1, false)?; }
        Ok(())
    }

    fn clause(&mut self, clause: &'a FnClause, can_declare: bool) -> Result<(), Refusal> {
        let mut mentioned = HashSet::new();
        let mut settled = HashSet::new();
        for node in clause.args.iter().chain(clause.guard.iter().flatten()) {
            let mut facts = SiteFacts::default();
            self.visit(node, &mut facts, 0, false)?;
            if !facts.aliases.is_empty() { return Err(alias_refusal()); }
            mentioned.extend(facts.mentioned);
        }
        for stmt in &clause.body {
            let binding = match stmt {
                Node::Match { pat, expr } => match &**pat {
                    Node::Var(name) => Some((name.as_str(), &**expr)),
                    _ => None,
                },
                _ => None,
            };
            let mut facts = SiteFacts::default();
            self.visit(stmt, &mut facts, 0, true)?;
            if !facts.aliases.is_empty() && (facts.barrier
                || facts.aliases.iter().any(|&name|
                    !settled.contains(name) || binding.is_some_and(|(target, _)| target == name)))
            {
                return Err(alias_refusal());
            }
            if facts.barrier {
                // No assumptions about binding export or evaluation
                // order across a nested match/control-flow boundary.
                settled.clear();
            } else if let Some((name, rhs)) = binding {
                let fresh = can_declare && name != "_" && !mentioned.contains(name)
                    && source_int(rhs, &settled);
                // A repeated match is not a new proof, even if it
                // happens to succeed. Only retire the affected name.
                settled.remove(name);
                if fresh { settled.insert(name); }
            }
            mentioned.extend(facts.mentioned);
        }
        Ok(())
    }
}

fn alias_refusal() -> Refusal {
    refuse("require a dominating fresh i64 local or a literal at every direct call site")
}

fn ordinary_sequential_caller(module: &Module, key: &FnKey, clauses: &[FnClause]) -> bool {
    let [clause] = clauses else { return false; };
    let exported = module.exports.iter()
        .any(|(name, arity)| name == &key.0 && *arity == key.1 as i64);
    let mut names = HashSet::new();
    clause.guard.is_none() && (!exported || (key.0 == "main" && key.1 == 0))
        && clause.args.iter().all(|arg| matches!(arg, Node::Var(name)
            if name == "_" || names.insert(name.as_str())))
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
    let mut scan = SourceScan {
        keys, module_name: module.name.as_deref(), remaining: MAX_SOURCE_NODES,
    };
    for (key, clauses) in &module.funcs {
        let ordinary = ordinary_sequential_caller(module, key, clauses);
        for cl in clauses {
            scan.clause(cl, ordinary)?;
        }
    }
    Ok(())
}

impl Translator {
    pub(crate) fn function_uses_integer_guard_groups(&self, key: &FnKey) -> bool {
        self.module.get_func(key).is_some_and(|clauses| marked(clauses))
    }

    pub(crate) fn check_function_guard_argument_slots(
        &self, info: &FnInfo, args: &[(usize, Node)], env: &VEnv,
    ) -> Result<(), Refusal> {
        if !args.iter().any(|(_, arg)| matches!(arg, Node::Var(_)))
            || !self.function_uses_integer_guard_groups(&info.key)
        {
            return Ok(());
        }
        let ordinary = self.cur_fn.as_ref().is_some_and(|key|
            matches!(self.fn_info(key).kind.as_str(), "main" | "scalar"));
        let slots = args.iter().all(|(_, arg)| match arg {
            Node::Int(n) => *n != i64::MIN,
            Node::Var(name) => env.get(name).is_some_and(|value|
                value.ty == Ty::I64 && matches!(&value.code, Code::Str(code)
                    if code.parse::<i64>().is_ok()
                        || (crate::is_simple_path(code) && !code.contains('.')))),
            _ => false,
        });
        // The source proof already established integer provenance. At
        // emission merely check the existing slot, never coerce it or
        // rely on the tracer's static value.
        if ordinary && slots {
            Ok(())
        } else {
            Err(refuse("require already settled ordinary i64 argument slots"))
        }
    }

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
