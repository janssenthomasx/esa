//! G37: atom ordering context for list comparisons — the rank
//! expansion over the operands' statically-known atoms.
//!
//! Literal atoms take the enclosing function's input-table code when
//! the name is in it, else the GLOBAL code (expr.rs Node::Atom;
//! layout.rs collect_input_atoms gathers clause-arg + case-pattern
//! atoms). A list literal's statik comes from the static evaluator
//! (lower_list: ev with an empty env), so an all-literal list
//! carries Some(List(..)) while any var/param element makes it None
//! — exactly the literal/var vs param/mk discriminator (muse
//! #34344 (a)). The gate therefore admits only literal/var forms;
//! params, call results and mk returns refuse 4012 loudly.
//!
//! Distinct atoms are capped at 8 (G27 Dual precedent); beyond that
//! the expansion refuses instead of exploding.
//!
//! G39: a hetero list recurses per position (collect_value_atoms),
//! so mk(a, 1) / mk(b, 1) ranks through the same table as the
//! uniform atom-element case. Pairs are
//! (c1, c2) with name(c1) < name(c2), sorted alphabetically — the
//! same source (global_atoms / input table) the emitted array
//! elements were lowered from, so the ordering cannot silently
//! compute wrong (PLAN-gate37 max risk).
use esa_ast::{Ty, Val, Value};

use crate::Translator;

impl Translator {
    /// Less-pairs for an atom ordering, from both operands' statiks.
    /// None means "refuse 4012": an atom leaf is present but not a
    /// statically-known literal atom, a code cannot be resolved, or
    /// more than 8 distinct atoms are involved.
    pub(crate) fn atom_ord_pairs(
        &self,
        l: &Val,
        r: &Val,
        atoms: Option<&[(String, i64)]>,
    ) -> Option<Vec<(i64, i64)>> {
        let mut names: Vec<(String, i64)> = Vec::new();
        if !Self::collect_statik_atoms(&l.statik, &l.ty, atoms, &self.global_atoms, &mut names)
        {
            return None;
        }
        if !Self::collect_statik_atoms(&r.statik, &r.ty, atoms, &self.global_atoms, &mut names)
        {
            return None;
        }
        names.sort();
        names.dedup();
        if names.len() > 8 {
            return None;
        }
        let mut pairs = Vec::new();
        for i in 0..names.len() {
            for j in i + 1..names.len() {
                pairs.push((names[i].1, names[j].1));
            }
        }
        Some(pairs)
    }

    /// Walk (statik, ty) in parallel, collecting (name, emitted
    /// code) for every Atom leaf. A missing statik is fine only when
    /// the type cannot contain an atom; any Atom value forces the
    /// Atom arm (type must be Atom, code resolved by the same rule
    /// as expr.rs Node::Atom). List/Tuple values force structural
    /// recursion; other scalars carry no atoms.
    fn collect_statik_atoms(
        statik: &Option<Value>,
        ty: &Ty,
        atoms: Option<&[(String, i64)]>,
        global_atoms: &[(String, i64)],
        out: &mut Vec<(String, i64)>,
    ) -> bool {
        match statik {
            None => !Self::ty_has_atom(ty),
            Some(v) => Self::collect_value_atoms(v, ty, atoms, global_atoms, out),
        }
    }

    fn collect_value_atoms(
        v: &Value,
        ty: &Ty,
        atoms: Option<&[(String, i64)]>,
        global_atoms: &[(String, i64)],
        out: &mut Vec<(String, i64)>,
    ) -> bool {
        match v {
            Value::Atom(name) => {
                // G38: a true/false leaf is a Bool in the type
                // system (expr.rs Node::Atom) but an Atom in the
                // evaluator's Value (there is no Value::Bool) -- it
                // is a bool literal, not a rank atom: skip it (the
                // bool arm orders it) instead of failing the type
                // check. Without this, G37 regressed q_nest_ord_bool
                // (3-level bool ordering refused 4012; census 103
                // vs the expected ~104).
                if name == "true" || name == "false" {
                    return true;
                }
                if !matches!(ty, Ty::Atom) {
                    return false;
                }
                let code = match atoms
                    .and_then(|t| t.iter().find(|(n, _)| n == name))
                {
                    Some((_, c)) => *c,
                    None => match global_atoms.iter().find(|(n, _)| n == name) {
                        Some((_, c)) => *c,
                        None => return false,
                    },
                };
                out.push((name.clone(), code));
                true
            }
            Value::List(items) => {
                match ty {
                    Ty::List(inner, _) => items.iter().all(|it| {
                        Self::collect_value_atoms(it, inner, atoms, global_atoms, out)
                    }),
                    // G39: a hetero list recurses per position (the
                    // same shape as the Tuple arm); a length mismatch
                    // refuses.
                    Ty::HeteroList(tys) => {
                        if items.len() != tys.len() {
                            return false;
                        }
                        items.iter().zip(tys.iter()).all(|(it, t)| {
                            Self::collect_value_atoms(it, t, atoms, global_atoms, out)
                        })
                    }
                    _ => false,
                }
            }
            Value::Tuple(items) => {
                let tys = match ty {
                    Ty::TupleVal(tys) => tys,
                    _ => return false,
                };
                if items.len() != tys.len() {
                    return false;
                }
                items
                    .iter()
                    .zip(tys.iter())
                    .all(|(it, t)| Self::collect_value_atoms(it, t, atoms, global_atoms, out))
            }
            _ => true,
        }
    }

    /// Whether a type can contain an atom leaf (used when the statik
    /// is missing: a param/call result of such a type refuses).
    fn ty_has_atom(ty: &Ty) -> bool {
        match ty {
            Ty::Atom => true,
            Ty::List(inner, _) => Self::ty_has_atom(inner),
            Ty::TupleVal(tys) => tys.iter().any(Self::ty_has_atom),
            Ty::HeteroList(tys) => tys.iter().any(Self::ty_has_atom),
            _ => false,
        }
    }
}
