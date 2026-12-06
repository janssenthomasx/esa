//! G37: exact list equality (`=:=`, `=/=`) — moved out of list_eq.rs
//! (PLAN-gate37: split first, then add arms; list_eq.rs was 691
//! lines). The `=:=` cluster lowers to a length check plus a while
//! loop comparing elements pairwise with no coercion (G30); nested
//! elements route back to list_eq::lower_list_nest.
//!
//! G37 adds the statik-driven F64 arm for mixed int/float literals
//! (see lower_list_exact).
use crate::list_eq::list_refusal;
use crate::{Translator, Writer};
use esa_ast::{Code, Refusal, Ty, Val, Value};

impl Translator {
    /// Emit the length check + while loop for `=:=` / `=/=` on two
    /// lists (G30: exact equality -- numbers are NOT coerced, so
    /// `[1] =:= [1.0]` is false). Static element-type mismatches
    /// between numbers fold to a constant. G37: an F64 pair with
    /// all-numeric literal statiks takes the per-index arm below
    /// (retires neg_str_exact_mixed); other F64 pairs still refuse
    /// 4012 (a literal like `[1, 2.5]` joins to F64 at emission).
    /// Nested-list elements refuse 4012, like `==`.
    pub(crate) fn lower_list_exact(
        &mut self,
        op: &str,
        l: &Val,
        r: &Val,
        le: &Ty,
        re: &Ty,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        // Number-vs-atom and I64-vs-F64 are provably unequal by
        // exact equality (Erlang term order / strict number tags).
        let num_atom = (matches!(le, Ty::I64 | Ty::F64) && re == &Ty::Atom)
            || (le == &Ty::Atom && matches!(re, Ty::I64 | Ty::F64));
        let num_mixed = matches!(le, Ty::I64 | Ty::F64)
            && matches!(re, Ty::I64 | Ty::F64)
            && le != re;
        // G41: Bytes vs number is provably unequal by exact
        // equality (Erlang term order: number < binary).
        let bytes_num = (le == &Ty::Bytes && matches!(re, Ty::I64 | Ty::F64))
            || (matches!(le, Ty::I64 | Ty::F64) && re == &Ty::Bytes);
        if num_atom || num_mixed || bytes_num {
            let c = op == "=/=";
            return Ok(Val::new(Code::Str(c.to_string()), Ty::Bool, None));
        }
        // G32: nested-list elements take the recursive
        // static-length path (muse #32393); anything else falls
        // through to the exact element-wise loop below.
        if crate::nest_pair::is_listish(le) || crate::nest_pair::is_listish(re) {
            return self.lower_list_nest(true, op == "=/=", l, r, le, re, w);
        }
        // G37: F64-vs-F64 with mixed int/float literal statiks —
        // the literal joins to F64 at emission, but the statik keeps
        // the original element types, so exactness is recoverable
        // per index (retires neg_str_exact_mixed). Both operands
        // must carry a List statik of all-numeric elements;
        // anything else falls through to the loop below, which
        // refuses (list_elem_exact has no F64 arm).
        if le == &Ty::F64 && re == &Ty::F64 {
            if let (Some(Value::List(ls)), Some(Value::List(rs))) =
                (&l.statik, &r.statik)
            {
                if ls
                    .iter()
                    .all(|v| matches!(v, Value::Int(_) | Value::Float(_)))
                    && rs
                        .iter()
                        .all(|v| matches!(v, Value::Int(_) | Value::Float(_)))
                {
                    return self.lower_list_exact_mixed(l, r, ls, rs, op, w);
                }
            }
        }
        let (arr_l, len_l) = match &l.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_refusal()),
        };
        let (arr_r, len_r) = match &r.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_refusal()),
        };
        let arr_l = self.materialize(&arr_l, w);
        let arr_r = self.materialize(&arr_r, w);
        let len_l = self.materialize(&len_l, w);
        let len_r = self.materialize(&len_r, w);
        let res = self.tmp();
        w.w(&format!("let {} = ({} == {});", res, len_l, len_r));
        let idx = self.tmp();
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} && {} < {}", res, idx, len_l));
        let cmp = self.list_elem_exact(
            le,
            re,
            &format!("{}[{}]", arr_l, idx),
            &format!("{}[{}]", arr_r, idx),
        )?;
        w.w(&format!("{} = {};", res, cmp));
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        let code = if op == "=/=" {
            format!("(!{})", res)
        } else {
            res
        };
        Ok(Val::new(Code::Str(code), Ty::Bool, None))
    }

    /// G37: unrolled per-index exact comparison for two
    /// F64-joined lists whose statiks are all-numeric. Length check
    /// first, then per index (guarded by `if (res)`): an Int-vs-
    /// Float index is statically false; same-type indices compare
    /// the runtime values (both fit in f64 exactly when |v| < 2^53
    /// for ints, else the statik-derived constant). Genuine
    /// element-wise exactness: types from the statik, values at
    /// runtime — not wholesale constant folding.
    fn lower_list_exact_mixed(
        &mut self,
        l: &Val,
        r: &Val,
        ls: &[Value],
        rs: &[Value],
        op: &str,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let (arr_l, len_l) = match &l.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_refusal()),
        };
        let (arr_r, len_r) = match &r.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_refusal()),
        };
        let arr_l = self.materialize(&arr_l, w);
        let arr_r = self.materialize(&arr_r, w);
        let len_l = self.materialize(&len_l, w);
        let len_r = self.materialize(&len_r, w);
        let res = self.tmp();
        w.w(&format!("let {} = ({} == {});", res, len_l, len_r));
        let n = ls.len().min(rs.len());
        for i in 0..n {
            w.open(&format!("if ({})", res));
            match (&ls[i], &rs[i]) {
                (Value::Int(a), Value::Int(b)) => {
                    if a.abs() < (1i64 << 53) && b.abs() < (1i64 << 53) {
                        w.w(&format!(
                            "{} = ({}[{}] == {}[{}]);",
                            res, arr_l, i, arr_r, i
                        ));
                    } else {
                        w.w(&format!("{} = {};", res, a == b));
                    }
                }
                (Value::Float(_), Value::Float(_)) => {
                    w.w(&format!(
                        "{} = ({}[{}] == {}[{}]);",
                        res, arr_l, i, arr_r, i
                    ));
                }
                _ => {
                    w.w(&format!("{} = false;", res));
                }
            }
            w.close();
        }
        let code = if op == "=/=" {
            format!("(!{})", res)
        } else {
            res
        };
        Ok(Val::new(Code::Str(code), Ty::Bool, None))
    }

    /// One element-pair exact comparison as an SLA bool expression.
    /// Like list_elem_cmp but numbers are never coerced: I64 vs F64
    /// is already folded by the caller, and an F64 pair refuses
    /// (its elements may be ints coerced at literal construction).
    pub(crate) fn list_elem_exact(
        &self,
        le: &Ty,
        re: &Ty,
        lc: &str,
        rc: &str,
    ) -> Result<String, Refusal> {
        // Both integers: exact.
        if le == &Ty::I64 && re == &Ty::I64 {
            return Ok(format!("({} == {})", lc, rc));
        }
        // Both atoms: compare codes (identity is exact).
        if le == &Ty::Atom && re == &Ty::Atom {
            let lv = Val::new(Code::Str(lc.to_string()), le.clone(), None);
            let rv = Val::new(Code::Str(rc.to_string()), re.clone(), None);
            let lv = self.coerce(&lv, &Ty::I64)?;
            let rv = self.coerce(&rv, &Ty::I64)?;
            return Ok(format!(
                "({} == {})",
                lv.code.as_str(),
                rv.code.as_str()
            ));
        }
        // Both bools.
        if le == &Ty::Bool && re == &Ty::Bool {
            return Ok(format!("({} == {})", lc, rc));
        }
        // Both Bytes: bytes_eq is exact.
        if le == &Ty::Bytes && re == &Ty::Bytes {
            return Ok(format!("(bytes_eq(&{}, &{}))", lc, rc));
        }
        Err(list_refusal())
    }
}
