//! Names for private ordinary functions whose source name is reserved in SLA.
use crate::{Translator, node_children};
use esa_ast::{BinSize, FnInfo, Node, Ty};
use std::collections::HashSet;

// The suffix is numeric so these cannot be generated *_rec or *_round
// definitions. This prefix is distinct from the imported and synthesized
// helpers. Source functions may still use it through quoted atoms.
const PREFIX: &str = "__erlsa_private_select_";

fn reserve_variable(name: &str, occupied: &mut HashSet<String>) {
    let lowered = name.to_ascii_lowercase();
    if lowered.starts_with(PREFIX) {
        occupied.insert(lowered);
    }
}

fn reserve_node_variables(node: &Node, occupied: &mut HashSet<String>) {
    match node {
        Node::Var(name) | Node::BinSeg { size: BinSize::Var(name), .. } =>
            reserve_variable(name, occupied),
        _ => {}
    }
    for child in node_children(node) {
        reserve_node_variables(&child, occupied);
    }
}

impl Translator {
    pub(super) fn allocate_private_select_symbol(&self) -> Option<String> {
        if self.module.has_opaque_attributes || self.mb_uses
            || !self.spawn_pids.is_empty() || !self.spawn_map.is_empty()
            || self.module.exports.iter().any(|(name, _)| name == "select")
        {
            return None;
        }
        // Leave same-name arities, public functions and specialized emission
        // paths alone. Only a normal private scalar select/0 is established.
        let mut choices = self.fns.iter().filter(|(key, _)| key.0 == "select");
        let (key, info) = choices.next()?;
        if key.1 != 0 || choices.next().is_some() || self.funref_only.contains(key)
            || info.kind != "scalar"
            || !matches!(info.ret_type, Some(Ty::I64 | Ty::F64 | Ty::Bool | Ty::Atom))
        {
            return None;
        }

        let mut occupied = HashSet::new();
        for ((name, _), clauses) in &self.module.funcs {
            if name.starts_with(PREFIX) {
                occupied.insert(name.clone());
            }
            for clause in clauses {
                // A lowered parameter can shadow a function even when the
                // two original Erlang namespaces were distinct.
                for node in clause.args.iter().chain(clause.guard.iter().flatten()).chain(&clause.body) {
                    reserve_node_variables(node, &mut occupied);
                }
            }
        }
        (0..=occupied.len()).map(|n| format!("{PREFIX}{n}"))
            .find(|name| !occupied.contains(name))
    }

    pub(crate) fn sla_function_symbol<'a>(&'a self, info: &'a FnInfo) -> &'a str {
        if info.kind == "scalar" && info.key.0 == "select" && info.key.1 == 0 {
            if let Some(name) = &self.private_select_symbol {
                return name;
            }
        }
        &info.key.0
    }
}
