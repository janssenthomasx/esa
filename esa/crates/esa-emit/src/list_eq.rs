//! G28: element-wise list equality (==, /=).
//!
//! A list value is `Code::Pair(arr, len)` with `Ty::List(elem, _)`.
//! The runtime length is the Pair's len expression — the Ty's `n` is
//! a static capacity/max (join_types takes the max), not authoritative
//! for dynamic lists. `==` / `/=` on two lists lowers to a length
//! check plus a while loop comparing elements pairwise (the while
//! form `while res && i < len` is verified by /home/ctyun/g28-probe/
//! t15.sla: BUILD_RC=0, exe prints false for [1,2,3] vs [1,2,4]).
//! The element comparison mirrors the scalar arm in expr.rs (numbers
//! coerce, atoms compare by code, Bytes go through bytes_eq).
//! Anything else on a list operand still refuses 4012 with the
//! pre-G28 message.
use crate::{Translator, Writer};
use esa_ast::{Code, Refusal, Ty, Val};

/// The pre-G28 refusal for list comparisons, kept verbatim so
/// still-refused shapes (ordering, =:=, nested elements) report the
/// same code and message as before.
fn list_refusal() -> Refusal {
    Refusal::new(
        "4012",
        "equality comparison on lists not supported".to_string(),
    )
}

impl Translator {
    /// Lower a comparison in which at least one operand is a list
    /// (Code::Pair) or a byte slice (Code::Slice). Only `==` and `/=`
    /// on two lists are implemented; a list against a concrete
    /// non-list folds by Erlang term order; every other shape
    /// refuses 4012.
    pub fn lower_list_comparison(
        &mut self,
        op: &str,
        l: Val,
        r: Val,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let lt = l.ty.clone();
        let rt = r.ty.clone();
        let l_pair = matches!(l.code, Code::Pair(..));
        let r_pair = matches!(r.code, Code::Pair(..));
        // Both lists: element-wise == / /=.
        if l_pair && r_pair {
            if !matches!(op, "==" | "/=") {
                return Err(list_refusal());
            }
            let (le, re) = match (&lt, &rt) {
                (Ty::List(le, _), Ty::List(re, _)) => {
                    (le.as_ref().clone(), re.as_ref().clone())
                }
                _ => return Err(list_refusal()),
            };
            return self.lower_list_eq(op, &l, &r, &le, &re, w);
        }
        // One list against a concrete non-list: fold by Erlang term
        // order. A list is never equal to a number, atom, tuple,
        // map or nil, and is smaller than a bitstring (a bitstring
        // operand is diverted to lower_binary_comparison before
        // this point, so it cannot appear here). Dual is not folded:
        // it stays refused by the Dual arm in expr.rs.
        if l_pair || r_pair {
            let other = if l_pair { rt } else { lt };
            if matches!(
                other,
                Ty::I64
                    | Ty::F64
                    | Ty::Bool
                    | Ty::Atom
                    | Ty::TupleVal(..)
                    | Ty::Struct(..)
                    | Ty::Res
            ) {
                let c = match op {
                    "==" | "=:= " | "=:=" => false,
                    "/=" | "=/=" => true,
                    _ => return Err(list_refusal()),
                };
                return Ok(Val::new(
                    Code::Str(c.to_string()),
                    Ty::Bool,
                    None,
                ));
            }
        }
        Err(list_refusal())
    }

    /// Emit the length check + while loop for `==` / `/=` on two
    /// lists. Returns the result temp (negated for `/=`).
    fn lower_list_eq(
        &mut self,
        op: &str,
        l: &Val,
        r: &Val,
        le: &Ty,
        re: &Ty,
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
        // Bind array/length expressions to temps unless they are
        // already plain paths — the loop re-reads them per element
        // (materialize_byteslice precedent in slice_mat.rs).
        let arr_l = self.materialize(&arr_l, w);
        let arr_r = self.materialize(&arr_r, w);
        let len_l = self.materialize(&len_l, w);
        let len_r = self.materialize(&len_r, w);
        let res = self.tmp();
        w.w(&format!("let {} = ({} == {});", res, len_l, len_r));
        let idx = self.tmp();
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} && {} < {}", res, idx, len_l));
        let cmp = self.list_elem_cmp(
            le,
            re,
            &format!("{}[{}]", arr_l, idx),
            &format!("{}[{}]", arr_r, idx),
        )?;
        w.w(&format!("{} = {};", res, cmp));
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        let code = if op == "/=" {
            format!("(!{})", res)
        } else {
            res
        };
        Ok(Val::new(Code::Str(code), Ty::Bool, None))
    }

    /// One element-pair comparison as an SLA bool expression.
    /// Mirrors the scalar arm in expr.rs for the covered element
    /// types; anything else refuses 4012.
    fn list_elem_cmp(
        &self,
        le: &Ty,
        re: &Ty,
        lc: &str,
        rc: &str,
    ) -> Result<String, Refusal> {
        // Both numbers: coerce to the common type, then ==.
        if matches!(le, Ty::I64 | Ty::F64) && matches!(re, Ty::I64 | Ty::F64) {
            let t = if le == &Ty::F64 || re == &Ty::F64 {
                Ty::F64
            } else {
                Ty::I64
            };
            let lv = Val::new(Code::Str(lc.to_string()), le.clone(), None);
            let rv = Val::new(Code::Str(rc.to_string()), re.clone(), None);
            let lv = self.coerce(&lv, &t)?;
            let rv = self.coerce(&rv, &t)?;
            return Ok(format!(
                "({} == {})",
                lv.code.as_str(),
                rv.code.as_str()
            ));
        }
        // Both atoms: compare codes.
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
        // Both Bytes: bytes_eq. The &arr[i] form is precedented in
        // keys_ret.sla: bytes_eq(&m.vals[t5].k, &t2).
        if le == &Ty::Bytes && re == &Ty::Bytes {
            return Ok(format!("(bytes_eq(&{}, &{}))", lc, rc));
        }
        // Number vs atom: never equal (Erlang term order).
        if (matches!(le, Ty::I64 | Ty::F64) && re == &Ty::Atom)
            || (le == &Ty::Atom && matches!(re, Ty::I64 | Ty::F64))
        {
            return Ok("false".to_string());
        }
        Err(list_refusal())
    }
}
