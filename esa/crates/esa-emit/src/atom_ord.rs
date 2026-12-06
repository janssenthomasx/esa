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
//! params refuse 4012 loudly (G40 admits mk call-result returns;
//! see below).
//!
//! G40 (item 3): a call-result side (mk(X)) still has no statik --
//! the callee's body binds its params with statik None and main is
//! lowered after it, so there is no caller-env statik to thread in
//! (PLAN G1's premise does not hold). atom_ord_pairs therefore falls
//! back to the whole-module atom universe for such a side (a
//! superset of pairs is sound; codes resolve through the global
//! table only, which is injective). Admitted while the universe has
//! at most 8 atoms; beyond that the form still refuses 4012.
//!
//! The fallback applies ONLY to a function-call return (the "list"
//! out-scheme, Code::Pair("{tmp}.vals", "{tmp}.n")). A literal array,
//! a bare parameter, or a cons-built value keeps refusing 4012: the
//! G37 literal/var boundary (muse #34344 (a)) stays in force for
//! those forms (neg_nest_ord_atom_param pins [[A]] < [[b]]).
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
use esa_ast::{Code, Node, Ty, Val, Value};

use crate::{node_children, Translator};

impl Translator {
    /// Less-pairs for an atom ordering, from both operands' statiks.
    /// None means "refuse 4012": an atom leaf is present but not a
    /// statically-known literal atom, a code cannot be resolved, or
    /// more than 8 distinct atoms are involved.
    ///
    /// G40 (item 3): when a side's static collection fails ONLY
    /// because its statik is missing AND the side is a function-call
    /// return (mk(X) -- f's body binds X with statik None, and main
    /// is lowered after f, so no caller-env statik exists to pass),
    /// fall back to the whole-module atom universe (see
    /// module_atom_universe): a superset of pairs is sound because
    /// the Atom arm only fires a pair's code-equality conditions
    /// for atoms actually present, and equal codes leave ord
    /// unchanged. A literal array, a bare parameter, or a cons-built
    /// value is not a call result and still refuses (G37 boundary;
    /// neg_nest_ord_atom_param). Any other failure mode still refuses.
    pub(crate) fn atom_ord_pairs(
        &mut self,
        l: &Val,
        r: &Val,
        atoms: Option<&[(String, i64)]>,
    ) -> Option<Vec<(i64, i64)>> {
        let mut names: Vec<(String, i64)> = Vec::new();
        let l_ok = Self::collect_statik_atoms(
            &l.statik,
            &l.ty,
            atoms,
            &self.global_atoms,
            &mut names,
        );
        let r_ok = Self::collect_statik_atoms(
            &r.statik,
            &r.ty,
            atoms,
            &self.global_atoms,
            &mut names,
        );
        if l_ok && r_ok {
            return Self::pairs_from_names(&mut names);
        }
        // Fallback: only when every failing side fails for missing
        // statik (a side that HAS statik but cannot be collected is
        // genuinely unrepresentable and still refuses).
        let l_needs = !l_ok
            && l.statik.is_none()
            && Self::ty_has_atom(&l.ty)
            && Self::is_call_result_list(l);
        let r_needs = !r_ok
            && r.statik.is_none()
            && Self::ty_has_atom(&r.ty)
            && Self::is_call_result_list(r);
        if !(l_needs || r_needs) {
            return None;
        }
        if (!l_ok && !l_needs) || (!r_ok && !r_needs) {
            return None;
        }
        let universe = self.module_atom_universe();
        if universe.is_empty() || universe.len() > 8 {
            return None;
        }
        let mut names: Vec<(String, i64)> = Vec::new();
        for n in &universe {
            // Codes resolve through the GLOBAL table only
            // (assign-on-demand): runtime list-element atoms are
            // global-coded, and global codes are injective, so no
            // degenerate (c, c) pair can arise from mixing the
            // per-function atoms table with global codes. The
            // memoising lookup makes the code used here agree with
            // the code a later-lowered caller passes for the same
            // atom.
            let code = self.atom_code_global(n);
            names.push((n.clone(), code));
        }
        Self::pairs_from_names(&mut names)
    }

    /// A list value returned by a function call (the "list"
    /// out-scheme, call.rs): Code::Pair("{tmp}.vals", "{tmp}.n").
    /// A literal array ("[[a]]"), a bare parameter, and a cons-built
    /// value (a fresh temp Pair) are not call results, so the G40
    /// universe fallback does not apply to them -- the G37
    /// literal/var boundary (muse #34344 (a)) stays in force there
    /// (neg_nest_ord_atom_param pins [[A]] < [[b]]). Bindings clone
    /// the Val, so a call result forwarded through a variable keeps
    /// this code and stays admitted.
    fn is_call_result_list(v: &Val) -> bool {
        match &v.code {
            Code::Pair(arr, len) => arr.ends_with(".vals") && len.ends_with(".n"),
            _ => false,
        }
    }

    /// Sort, dedup, cap at 8, and expand names into less-pairs.
    fn pairs_from_names(names: &mut Vec<(String, i64)>) -> Option<Vec<(i64, i64)>> {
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

    /// Every atom literal in the module (all functions' clause
    /// args, guards and bodies), sorted and deduped, excluding the
    /// bool literals true/false. This is the complete set of atoms
    /// that can appear in any list value at runtime: every atom
    /// value originates from a source literal (params take their
    /// values from call-site literals, which are in the sweep).
    /// It is independent of lowering order (main is lowered last),
    /// unlike global_atoms at an arbitrary lowering point.
    fn module_atom_universe(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (_, clauses) in &self.module.funcs {
            for cl in clauses {
                for a in &cl.args {
                    Self::collect_node_atoms(a, &mut out);
                }
                if let Some(guard) = &cl.guard {
                    for g in guard {
                        Self::collect_node_atoms(g, &mut out);
                    }
                }
                for s in &cl.body {
                    Self::collect_node_atoms(s, &mut out);
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Collect Node::Atom names under a node (true/false excluded).
    fn collect_node_atoms(node: &Node, out: &mut Vec<String>) {
        if let Node::Atom(a) = node {
            if a != "true" && a != "false" && !out.contains(a) {
                out.push(a.clone());
            }
        }
        for child in node_children(node) {
            Self::collect_node_atoms(&child, out);
        }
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
