//! Forwarding-aware widening (G53 D1): a parameter that is only ever
//! forwarded to the same Tri parameter of the same callee widens to
//! Tri. Runs at the end of infer(), after every param type is known
//! and before lower(). Monotone (only ever writes Ty::Tri) and
//! idempotent: infer() runs twice (new + emit) and the pass
//! re-applies cleanly on the second run.
use crate::Translator;
use esa_ast::{ BinSize, FnClause, FnKey, Node, Refusal, Ty };

/// Per-clause forward state: the variable being checked, the single
/// callee (name, arity) its forwards must all target, and the count
/// of direct forwards seen in this clause.
struct FwdState {
    var: String,
    callee: Option<FnKey>,
    count: usize,
}

impl Translator {
    /// Widen forwarding-only parameters to Tri, to a fixed point
    /// (chain h -> f -> g: g Tri widens f, then f Tri widens h).
    pub(crate) fn widen_fwd_types(&mut self) -> Result<(), Refusal> {
        loop {
            let mut changed = false;
            let keys: Vec<FnKey> =
                self.module.funcs.iter().map(|(k, _)| k.clone()).collect();
            for key in &keys {
                let scalar = self.has_fn(key) && self.fn_info(key).kind == "scalar";
                if key.0 == "main" || !scalar {
                    continue;
                }
                let n_params = self.fn_info(key).param_types.len();
                let clauses = self.module.get_func(key).cloned().unwrap_or_default();
                if clauses.is_empty() {
                    continue;
                }
                for j in 0..n_params {
                    // Already effectively Tri (guard-Tri or trace-Tri).
                    if !self.fn_info(key).is_tri(j) && self.fwd_param_ok(key, &clauses, j) {
                        self.fn_info_mut(key).param_types[j] = Ty::Tri;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }

    /// True when param `j` of `key` may widen to Tri: every clause
    /// binds it to a plain variable, the variable never appears in a
    /// guard or another pattern, every body occurrence is a direct
    /// forward to one single callee at position `j`, at least one
    /// forward exists, and that callee's own param `j` is Tri. A BL
    /// param never widens (a Tri triple cannot carry bytes/lists),
    /// nor does a non-scalar current type.
    fn fwd_param_ok(&self, key: &FnKey, clauses: &[FnClause], j: usize) -> bool {
        match self.fn_info(key).param_types.get(j) {
            Some(Ty::I64 | Ty::F64 | Ty::Atom | Ty::Dual) => {}
            _ => return false,
        }
        if self.fn_info(key).is_bl(j) {
            return false;
        }
        let mut callee: Option<FnKey> = None;
        for cl in clauses {
            let Some(Node::Var(v)) = cl.args.get(j) else {
                return false;
            };
            if v == "_" {
                return false;
            }
            if cl.args.iter().enumerate().any(|(k, p)| k != j && contains_var(p, v)) {
                return false;
            }
            if cl.guard.as_ref().map_or(false, |g| g.iter().any(|t| contains_var(t, v))) {
                return false;
            }
            let mut st = FwdState { var: v.clone(), callee: None, count: 0 };
            if !cl.body.iter().all(|s| check_expr(s, j, &mut st)) || st.count == 0 {
                return false;
            }
            match (&callee, &st.callee) {
                (None, Some(c)) => callee = Some(c.clone()),
                (Some(a), Some(b)) if a == b => {}
                _ => return false,
            }
        }
        let Some(ck) = callee else { return false; };
        let cscalar = self.module.has_func(&ck) && self.has_fn(&ck)
            && self.fn_info(&ck).kind == "scalar";
        if !cscalar {
            return false;
        }
        self.fn_info(&ck).is_tri(j)
    }
}

/// True when `node` contains a Var named `var` anywhere (patterns
/// included) — rejects guard uses and shadowing/rebinding positions.
fn contains_var(node: &Node, var: &str) -> bool {
    match node {
        Node::Var(v) => v == var,
        _ => crate::node_children(node).iter().any(|c| contains_var(c, var)),
    }
}

/// Check one expression position: every occurrence of the parameter
/// must be a direct argument of a call to the single callee at the
/// same position `j`. A bare Var is a non-forward use; a Var in a
/// pattern position (reached via node_children) is a shadowing bind,
/// also a failure. False on the first non-forward use.
fn check_expr(node: &Node, j: usize, st: &mut FwdState) -> bool {
    match node {
        Node::Var(v) => v != &st.var,
        Node::Call { module, name, args } if module.is_none() => {
            let ck = (name.clone(), args.len());
            args.iter().enumerate().all(|(k, a)| match a {
                Node::Var(v) if v == &st.var => {
                    if k != j {
                        return false;
                    }
                    match &st.callee {
                        None => st.callee = Some(ck.clone()),
                        Some(c) if *c == ck => {}
                        Some(_) => return false,
                    }
                    st.count += 1;
                    true
                }
                _ => check_expr(a, j, st),
            })
        }
        // node_children skips a binary segment's size, but a size can
        // be a variable (<<X:Sz>>) — a use, not a forward.
        Node::BinSeg { e, size, .. } => {
            !matches!(size, BinSize::Var(v) if v == &st.var) && check_expr(e, j, st)
        }
        _ => crate::node_children(node).iter().all(|c| check_expr(c, j, st)),
    }
}
