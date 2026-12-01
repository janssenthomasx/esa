//! Function kind classification — split out of lib.rs (700-line file cap).
use crate::Translator;
use esa_ast::{FnKey, Node};

impl Translator {
    pub(crate) fn detect_kind(&self, key: &FnKey, clauses: &[esa_ast::FnClause]) -> String {
        let (name, _arity) = key;
        if name == "main" {
            return "main".to_string();
        }
        let flat: Vec<&Node> = clauses
            .iter()
            .flat_map(|c| c.args.iter())
            .collect();
        if flat.iter().any(|p| matches!(p, Node::Bin { .. })) {
            return "binmatch".to_string();
        }
        if flat
            .iter()
            .any(|p| matches!(p, Node::Tuple(_) | Node::List { .. }))
        {
            if clauses.len() == 2
                && clauses[0].args.len() == 1
                && matches!(&clauses[0].args[0], Node::List { items, tail: None } if items.is_empty())
                && matches!(&clauses[1].args[0], Node::List { tail: Some(_), .. })
            {
                return "listrec".to_string();
            }
            // G11 Item 2: a function whose non-Var patterns are all
            // List patterns lowers as scalar (list-pattern
            // destructuring in scalar_clause_env/conds): multi-arg
            // functions, plus arity-1 functions with a named tail
            // variable (pass/1). Anything with a Tuple pattern stays
            // struct (arity refusal unchanged); arity-1 functions
            // without a named tail ([H|_], []) stay struct (G8 D2
            // behaviour for list_param_head/list_param_sum).
            let has_tuple = flat.iter().any(|p| matches!(p, Node::Tuple(_)));
            if !has_tuple {
                let arity = clauses[0].args.len();
                let named_tail = flat.iter().any(|p| list_has_named_tail(p));
                if arity >= 2 || named_tail {
                    return "scalar".to_string();
                }
            }
            return "struct".to_string();
        }
        // body is a binary construction?
        for c in clauses {
            for e in &c.body {
                if matches!(e, Node::Bin { .. }) {
                    return "binctor".to_string();
                }
            }
        }
        if self.is_actor_client(clauses) {
            return "actor_client".to_string();
        }
        if self.is_actor_server(clauses) {
            return "actor_server".to_string();
        }
        "scalar".to_string()
    }

    fn is_actor_server(&self, clauses: &[esa_ast::FnClause]) -> bool {
        for c in clauses {
            for e in &c.body {
                if matches!(e, Node::Receive { .. }) {
                    return true;
                }
            }
        }
        false
    }

    fn is_actor_client(&self, clauses: &[esa_ast::FnClause]) -> bool {
        for c in clauses {
            let mut arg_vars = Vec::new();
            for a in &c.args {
                if let Node::Var(v) = a {
                    arg_vars.push(v.clone());
                }
            }
            for e in &c.body {
                if let Node::Send { to, .. } = e {
                    if let Node::Var(v) = &**to {
                        if arg_vars.contains(v) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

}

/// Whether a pattern is a list pattern with a named (non-`_`) tail
/// variable (G11 Item 2): such a function cannot stay struct (the
/// struct lowering refuses a tail as a value), so it lowers scalar.
fn list_has_named_tail(p: &Node) -> bool {
    match p {
        Node::List { tail: Some(t), .. } => match &**t {
            Node::Var(v) => v != "_",
            _ => false,
        },
        _ => false,
    }
}
