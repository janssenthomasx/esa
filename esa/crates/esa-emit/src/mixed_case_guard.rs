//! Exact unlike-number comparison in a bounded private scalar case.
use crate::{expr::VEnv, node_children, Translator};
use esa_ast::{CaseClause, Code, FnInfo, FnKey, Module, Node, Ty};
use std::collections::HashSet;

const MAX_SOURCE_NODES: usize = 2048;
const MAX_DIRECT_CALLS: usize = 64;

fn literal_numeric_kind(node: &Node) -> Option<Ty> {
    match node {
        Node::Int(_) => Some(Ty::I64),
        Node::Float(value) if value.is_finite() => Some(Ty::F64),
        _ => None,
    }
}

fn check_call_sites(
    node: &Node, module: &Module, key: &FnKey, types: &[Ty], nodes: &mut usize, calls: &mut usize,
) -> Option<()> {
    *nodes = nodes.checked_sub(1)?;
    match node {
        Node::FunRef { name, arity } if *arity as usize == key.1 && name == &key.0 => return None,
        Node::Call { module: called_module, name, args } => {
            if name == "apply" || called_module.is_none()
                && name.starts_with(|c: char| c == '_' || c.is_ascii_uppercase())
            {
                return None;
            }
            if name == &key.0 && args.len() == key.1 {
                if called_module.is_some() {
                    if called_module == &module.name {
                        return None;
                    }
                } else {
                    *calls = calls.checked_add(1)?;
                    if *calls > MAX_DIRECT_CALLS || !args.iter().zip(types).all(|(arg, want)|
                        literal_numeric_kind(arg).as_ref() == Some(want))
                    {
                        return None;
                    }
                }
            }
        }
        _ => {}
    }
    for child in node_children(node) {
        check_call_sites(&child, module, key, types, nodes, calls)?;
    }
    Some(())
}

fn all_calls_use_numeric_literals(module: &Module, key: &FnKey, types: &[Ty]) -> bool {
    let mut nodes = MAX_SOURCE_NODES;
    let mut calls = 0;
    module.funcs.iter().all(|(_, clauses)| clauses.iter().all(|cl|
        cl.args.iter().chain(cl.guard.iter().flatten()).chain(&cl.body).all(|node|
            check_call_sites(node, module, key, types, &mut nodes, &mut calls).is_some())))
        && calls > 0
}

impl Translator {
    pub(crate) fn exact_private_mixed_case_guard(
        &self, test: &Node, branch: &CaseClause, env: &VEnv, info: &FnInfo,
    ) -> Option<&'static str> {
        let Node::BinOp { op, l, r } = test else { return None; };
        let answer = match op.as_str() {
            "=:=" | "=:= " => "false",
            "=/=" => "true",
            _ => return None,
        };
        if info.kind != "scalar" || branch.from_if || branch.integer_case_guards
            || self.mb_uses || !self.spawn_map.is_empty() || !self.spawn_pids.is_empty()
        {
            return None;
        }
        let key = self.cur_fn.as_ref()?;
        if self.module.has_opaque_attributes || self.funref_only.contains(key)
            || self.module.exports.iter().any(|(name, arity)| name == &key.0 && *arity as usize == key.1)
            || self.module.funcs.iter().filter(|(candidate, _)| candidate == key).count() != 1
            || !(1..=4).contains(&key.1) || info.param_types.len() != key.1
        {
            return None;
        }

        let [clause] = self.module.get_func(key)?.as_slice() else { return None; };
        if clause.guard.is_some() || clause.args.len() != key.1 {
            return None;
        }
        let mut names = HashSet::new();
        let mut lowered_names = HashSet::new();
        for arg in &clause.args {
            let Node::Var(name) = arg else { return None; };
            if name == "_" || !names.insert(name.as_str()) || !lowered_names.insert(name.to_ascii_lowercase()) {
                return None;
            }
        }
        let [Node::Case { expr, clauses }] = clause.body.as_slice() else { return None; };
        let Node::Var(subject) = &**expr else { return None; };
        let position = |name: &str| clause.args.iter().position(|arg|
            matches!(arg, Node::Var(var) if var == name));
        let subject_index = position(subject)?;
        if !(2..=8).contains(&clauses.len()) || !clauses.contains(branch)
            || !clauses.last().is_some_and(|cl|
                cl.guard.is_none() && matches!(&cl.pat, Node::Var(name) if name == "_"))
            || !clauses.iter().all(|cl|
                !cl.from_if && !cl.integer_case_guards
                    && matches!(&cl.pat, Node::Var(name) if !names.contains(name.as_str()))
                    && matches!(cl.body.as_slice(), [Node::Int(_)]))
        {
            return None;
        }

        let native_names = self.sla_param_names(key, info);
        let kind = |node: &Node| {
            if let Some(kind) = literal_numeric_kind(node) {
                return Some(kind);
            }
            let Node::Var(name) = node else { return None; };
            let index = if matches!(&branch.pat, Node::Var(alias) if alias != "_" && alias == name) {
                subject_index
            } else {
                position(name)?
            };
            let val = env.get(name)?;
            let expected = info.param_types.get(index)?;
            let Code::Str(code) = &val.code else { return None; };
            (val.ty == *expected && native_names.get(index) == Some(code)).then_some(val.ty.clone())
        };
        if !matches!((kind(l)?, kind(r)?), (Ty::I64, Ty::F64) | (Ty::F64, Ty::I64))
            || !all_calls_use_numeric_literals(&self.module, key, &info.param_types)
        {
            return None;
        }
        // The only reads are the original literal or already-bound
        // typed parameter. Their different source classes decide exact
        // identity; no coercion, evaluation replay, or sign test.
        Some(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(args: Vec<Node>) -> Node {
        Node::Call { module: None, name: "check".into(), args }
    }

    #[test]
    fn mixed_guard_call_proof_checks_every_argument_kind_in_untaken_source_too() {
        let key = ("check".into(), 2);
        let module = Module {
            name: Some("owner".into()),
            exports: vec![], funcs: vec![], records: vec![], has_opaque_attributes: false,
        };
        let ty = [Ty::I64, Ty::F64];
        let literal = call(vec![Node::Int(2), Node::Float(2.0)]);
        let wrong_class = call(vec![Node::Float(2.0), Node::Float(2.0)]);
        let unknown = call(vec![Node::Var("I".into()), Node::Float(2.0)]);
        let capture = Node::FunRef { name: "check".into(), arity: 2 };
        assert!(check_call_sites(&literal, &module, &key, &ty, &mut 32, &mut 0).is_some());
        for unsafe_proof in [wrong_class, unknown, capture] {
            let result = Node::Begin { body: vec![literal.clone(), unsafe_proof] };
            assert!(check_call_sites(&result, &module, &key, &ty, &mut 32, &mut 0).is_none());
        }
    }
}
