//! Boolean consumer of an existing scalar atom return. The producer
//! remains a regular local call returning its original parameter.
use crate::Translator;
use esa_ast::guarded_if::integer_if_print_args;
use esa_ast::{FnInfo, Node, Ty};
use std::collections::HashSet;

impl Translator {
    pub(crate) fn private_bool_operand_argument(
        &self, info: &FnInfo, args: &[Node],
    ) -> Option<(usize, bool)> {
        let key = &info.key;
        if !self.ordinary_strict_boolean_scope() || self.module.has_opaque_attributes
            || self.funref_only.contains(key) || info.kind != "scalar"
            || self.module.exports.iter().any(|(name, arity)| name == &key.0 && *arity as usize == key.1)
            || self.module.funcs.iter().filter(|(candidate, _)| candidate == key).count() != 1
            || !matches!(info.out_scheme.as_deref(), None | Some("atom" | "scalar"))
            || info.ret_type != Some(Ty::Atom) || !(1..=2).contains(&key.1)
            || args.len() != key.1 || info.param_types.len() != key.1
            || !info.input_atom_codes.is_empty()
        {
            return None;
        }
        let [clause] = self.module.get_func(key)?.as_slice() else { return None; };
        let (Node::Var(returned), prefix) = clause.body.split_last()? else { return None; };
        if clause.guard.is_some() || clause.args.len() != key.1 || prefix.len() > 4 {
            return None;
        }
        let mut source_names = HashSet::new();
        for (index, p) in clause.args.iter().enumerate() {
            let Node::Var(name) = p else { return None; };
            if name == "_" || !source_names.insert(name)
                || info.is_tri(index) || info.is_bl(index) || info.dual_kind(index).is_some()
            {
                return None;
            }
        }
        let native_names = self.sla_param_names(key, info);
        let mut native_slots = HashSet::new();
        if !native_names.iter().all(|name| native_slots.insert(name)) {
            return None;
        }

        let index = clause.args.iter().position(|p|
            matches!(p, Node::Var(name) if name == returned))?;
        let Node::Atom(literal) = &args[index] else { return None; };
        let boolean = match literal.as_str() {
            "true" => true,
            "false" => false,
            _ => return None,
        };
        if info.param_types[index] != Ty::Atom {
            return None;
        }
        // An existing, literal newline print can run before the
        // return without altering its immutable atom parameter.
        // Require all formatting arguments to be direct integers,
        // not computed values, projections or arbitrary effects.
        if !prefix.iter().all(|stmt| integer_if_print_args(stmt).is_some_and(|items|
            items.iter().all(|item| match item {
                Node::Int(value) => *value != i64::MIN,
                Node::Var(name) => clause.args.iter().position(|p|
                    matches!(p, Node::Var(formal) if formal == name))
                        .is_some_and(|j| j != index && info.param_types[j] == Ty::I64),
                _ => false,
            })))
        {
            return None;
        }
        // With at most one integer sibling there is no competing
        // argument prelude. Permit its old plain scalar call path
        // (which may have effects), not an opaque or projected slot.
        if !args.iter().enumerate().all(|(i, arg)| i == index
            || info.param_types[i] == Ty::I64 && self.ordinary_bool_sibling(arg))
        {
            return None;
        }
        Some((index, boolean))
    }

    fn ordinary_bool_sibling(&self, node: &Node) -> bool {
        if matches!(node, Node::Int(_)) {
            return true;
        }
        let Node::Call { module: None, name, args } = node else { return false; };
        args.iter().all(|arg| matches!(arg, Node::Int(_))) && self.fns.iter().any(|(key, info)|
            key.0 == *name && key.1 == args.len() && info.kind == "scalar"
                && info.ret_type == Some(Ty::I64) && info.param_types.len() == args.len()
                && info.param_types.iter().all(|ty| *ty == Ty::I64)
                && (0..args.len()).all(|i| !info.is_tri(i) && !info.is_bl(i) && info.dual_kind(i).is_none()))
    }
}
