//! G14 (C2): link-family parameters of non-main functions — the
//! L17 subset. A client function may link/unlink/monitor a pid
//! parameter; the bookkeeping is applied at the main/0 call site,
//! so the helper body only produces values (see lower_link_family
//! and apply_link_helper). The table is computed in infer() from
//! the module AST and filled with monitor ids in collect_mb.

use crate::{node_children, Translator};
use esa_ast::{FnKey, Node, Refusal};
use std::collections::HashSet;

/// One link-family operation a non-main function performs on one
/// of its formal parameters. `id` is the monitor ref id,
/// pre-assigned in collect_mb in a fixed (sorted function) order
/// so the helper body and its call sites agree on it.
#[derive(Clone)]
pub struct LinkParam {
    pub idx: usize,
    pub kind: String,
    pub id: Option<i64>,
}

/// Recursively collect (param index, link/unlink/monitor) ops on
/// formal parameters from one clause body.
fn collect_link_ops(params: &[String], node: &Node, ops: &mut Vec<(usize, String)>) {
    if let Node::Call { module, name, args } = node {
        if module.is_none() {
            match name.as_str() {
                "link" | "unlink" => {
                    if let Some(Node::Var(v)) = args.first() {
                        if let Some(idx) = params.iter().position(|p| p == v) {
                            let op = (idx, name.clone());
                            if !ops.contains(&op) {
                                ops.push(op);
                            }
                        }
                    }
                }
                "monitor" => {
                    if args.len() == 2 {
                        if let Some(Node::Var(v)) = args.get(1) {
                            if let Some(idx) = params.iter().position(|p| p == v) {
                                let op = (idx, name.clone());
                                if !ops.contains(&op) {
                                    ops.push(op);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    for child in node_children(node) {
        collect_link_ops(params, &child, ops);
    }
}

/// Recursively collect parameter indexes of this function that are
/// passed into a link-helper's pid slot.
fn collect_pid_pass(
    link_params: &std::collections::HashMap<FnKey, Vec<LinkParam>>,
    param_names: &[Option<String>],
    node: &Node,
    out: &mut HashSet<usize>,
) {
    if let Node::Call { module, name, args } = node {
        if module.is_none() {
            let ckey: FnKey = (name.clone(), args.len());
            if let Some(cparams) = link_params.get(&ckey) {
                for p in cparams {
                    if let Some(Node::Var(v)) = args.get(p.idx) {
                        if let Some(pos) = param_names
                            .iter()
                            .position(|pn| pn.as_deref() == Some(v.as_str()))
                        {
                            out.insert(pos);
                        }
                    }
                }
            }
        }
    }
    for child in node_children(node) {
        collect_pid_pass(link_params, param_names, &child, out);
    }
}

impl Translator {
    /// Walk every non-main function's clauses and record, per
    /// function, the (param index, link/unlink/monitor) operations
    /// it performs on its formal parameters — the L17 subset. A
    /// function's link parameters must be the same in every clause
    /// (the call site applies the bookkeeping without knowing which
    /// clause will run, so differing sets would over-link); a
    /// function whose clauses disagree is refused 3004 here. Any
    /// other link-family call (a non-parameter target, demonitor,
    /// process_flag) is NOT recorded — collect_mb refuses it 3004.
    pub fn collect_link_params(&mut self) -> Result<(), Refusal> {
        let keys: Vec<FnKey> =
            self.module.funcs.iter().map(|(k, _)| k.clone()).collect();
        for key in &keys {
            if key.0 == "main" {
                continue;
            }
            let clauses = self.module.get_func(key).unwrap().clone();
            let mut per_clause: Vec<Vec<(usize, String)>> = Vec::new();
            for cl in &clauses {
                let params: Vec<String> =
                    cl.args.iter().filter_map(|a| match a {
                        Node::Var(v) => Some(v.clone()),
                        _ => None,
                    }).collect();
                let mut ops: Vec<(usize, String)> = Vec::new();
                for stmt in &cl.body {
                    collect_link_ops(&params, stmt, &mut ops);
                }
                ops.sort();
                per_clause.push(ops);
            }
            if per_clause.is_empty() {
                continue;
            }
            let first = &per_clause[0];
            if per_clause.iter().any(|ops| ops != first) {
                return Err(Refusal::new(
                    "3004",
                    format!(
                        "{} has different link parameters per clause; \
                         link helpers must link the same parameters \
                         in every clause",
                        key.0
                    ),
                ));
            }
            if !first.is_empty() {
                self.link_params.insert(
                    key.clone(),
                    first
                        .iter()
                        .map(|(idx, kind)| LinkParam {
                            idx: *idx,
                            kind: kind.clone(),
                            id: None,
                        })
                        .collect(),
                );
            }
        }
        Ok(())
    }

    /// The parameter indexes of `key` that are pids for link
    /// purposes — the function's own link parameters, plus
    /// parameters it passes into a link-helper's pid slot. The
    /// trace cannot see these (the evaluator refuses actor
    /// constructs), so infer_fn_types types them I64 directly.
    pub(crate) fn pid_param_idxs(&self, key: &FnKey) -> HashSet<usize> {
        let mut out: HashSet<usize> = HashSet::new();
        if let Some(params) = self.link_params.get(key) {
            for p in params {
                out.insert(p.idx);
            }
        }
        let Some(clauses) = self.module.get_func(key) else {
            return out;
        };
        let param_names: Vec<Option<String>> = clauses[0]
            .args
            .iter()
            .map(|a| match a {
                Node::Var(v) => Some(v.clone()),
                _ => None,
            })
            .collect();
        for cl in clauses {
            for stmt in &cl.body {
                collect_pid_pass(&self.link_params, &param_names, stmt, &mut out);
            }
        }
        out
    }
}
