//! G42: other_tag fallback safety check, split out of call.rs
//! (700-line file cap). Decides whether the catch-all other_tag
//! fallback in lower_local_call may be emitted for a callee.
use crate::Translator;
use esa_ast::{FnInfo, Refusal};

impl Translator {
    /// G10 (L7): refuse the other_tag fallback when any clause of the
    /// callee could spuriously match the zeroed fields. A clause is
    /// fallback-unsafe when its condition set is non-empty, contains
    /// no Tag condition, and every pattern condition holds on zeroed
    /// fields (Cond::zero_satisfied); guards are treated
    /// conservatively as satisfiable (their SLA semantics and Erlang
    /// evaluation semantics differ on `=:=` over mixed int/float, so
    /// per-guard evaluation could miss a match). A clause with no
    /// conditions at all is the catch-all when it is the last clause
    /// (safe: it is meant to catch fallback values, e.g. match_depth
    /// classify(42)); anywhere else it matches unconditionally and is
    /// unsafe. A clause with a Tag condition is always safe: the
    /// fallback tag (other_tag) never equals a real clause tag.
    /// Callees whose clause conditions were never inferred
    /// (funref-only functions) are refused too: safety cannot be
    /// shown. Returns Ok(()) when the fallback is safe to emit.
    pub(crate) fn check_fallback_safe(&self, info: &FnInfo) -> Result<(), Refusal> {
        let clauses = match self.module.get_func(&info.key) {
            Some(cs) => cs,
            None => {
                return Err(Refusal::new(
                    "4011",
                    format!(
                        "other_tag fallback for {}/{}: callee not found",
                        info.key.0, info.key.1
                    ),
                ));
            }
        };
        let n = clauses.len();
        for (ci, cl) in clauses.iter().enumerate() {
            let conds = info.clause_conds.get(ci).cloned().unwrap_or_default();
            let has_guard = cl.guard.as_ref().map(|g| !g.is_empty()).unwrap_or(false);
            let unsafe_clause = if conds.is_empty() && !has_guard {
                // No conditions: catch-all only when last.
                ci + 1 != n
            } else {
                conds.iter().all(|c| c.zero_satisfied(info.other_tag))
            };
            if unsafe_clause {
                return Err(Refusal::new(
                    "4011",
                    format!(
                        "other_tag fallback for {}/{} would spuriously match tag-less clause {} on zeroed fields",
                        info.key.0, info.key.1, ci + 1
                    ),
                ));
            }
        }
        Ok(())
    }
}
