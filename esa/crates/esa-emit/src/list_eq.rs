//! G28: element-wise list equality (==, /=).
//! G29: lexicographic list ordering (<, =<, >, >=).
//!
//! A list value is `Code::Pair(arr, len)` with `Ty::List(elem, _)`.
//! The runtime length is the Pair's len expression — the Ty's `n` is
//! a static capacity/max (join_types takes the max), not authoritative
//! for dynamic lists. `==` / `/=` on two lists lowers to a length
//! check plus a while loop comparing elements pairwise (the while
//! form `while res && i < len` is verified by /home/ctyun/g28-probe/
//! t15.sla: BUILD_RC=0, exe prints false for [1,2,3] vs [1,2,4]).
//! Ordering lowers to a three-way `ord` (-1/0/1) walk: the while
//! form `while ord == 0 && i < min_len` with if-statement element
//! steps and a post-loop prefix fixup is verified by
//! /home/ctyun/g29-probe/t03.sla (BUILD_RC=0, exe prints -1/1/-1).
//! The element comparison mirrors the scalar arm in expr.rs (numbers
//! coerce, atoms compare by code, Bytes go through bytes_eq).
//! Anything else on a list operand still refuses 4012 with the
//! pre-G28 message.
use crate::nest_shape::{NestShape, nest_shape};
use crate::{Translator, Writer};
use esa_ast::{Code, Refusal, RuntimeShape, Ty, Val};

/// The pre-G28 refusal for list comparisons, kept verbatim so
/// still-refused shapes (ordering, =:=, nested elements) report the
/// same code and message as before.
fn list_refusal() -> Refusal {
    Refusal::new(
        "4012",
        "equality comparison on lists not supported".to_string(),
    )
}

/// Refusal for list ordering shapes G29 does not lower (atom
/// elements, nested-list elements, anything outside the element
/// gate). Same code 4012, message names ordering.
pub(crate) fn list_ord_refusal() -> Refusal {
    Refusal::new(
        "4012",
        "ordering comparison on lists not supported".to_string(),
    )
}

impl Translator {
    /// Lower a comparison in which at least one operand is a list
    /// (Code::Pair) or a byte slice (Code::Slice). `==` and `/=` on
    /// two lists are element-wise (G28); `<`, `=<`, `>` and `>=` on
    /// two lists are lexicographic (G29); a list against a concrete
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
        // Both lists: element-wise == / /= (G28) or lexicographic
        // ordering (G29).
        if l_pair && r_pair {
            let (le, re) = match (&lt, &rt) {
                (Ty::List(le, _), Ty::List(re, _)) => {
                    (le.as_ref().clone(), re.as_ref().clone())
                }
                _ => return Err(list_refusal()),
            };
            return match op {
                "==" | "/=" => self.lower_list_eq(op, &l, &r, &le, &re, w),
                "=:=" | "=:= " | "=/=" => {
                    self.lower_list_exact(op, &l, &r, &le, &re, w)
                }
                "<" | "=<" | "<=" | ">" | ">=" => {
                    self.lower_list_ord(op, &l, &r, &le, &re, w)
                }
                _ => Err(list_refusal()),
            };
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
                // The list outranks every concrete non-list type
                // that reaches this arm (number < atom < ... < tuple
                // < map < nil < list), so list-vs-other ordering is
                // constant once the side is known.
                let list_left = l_pair;
                let c = match op {
                    "==" | "=:= " | "=:=" => false,
                    "/=" | "=/=" => true,
                    "<" | "=<" | "<=" => !list_left,
                    ">" | ">=" => list_left,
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
        // G32: nested-list elements take the recursive
        // static-length path (muse #32393); anything else falls
        // through to the flat element-wise loop below.
        if matches!(le, Ty::List(..)) || matches!(re, Ty::List(..)) {
            return self.lower_list_nest(false, op == "/=", l, r, le, re, w);
        }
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

    /// Emit the three-way walk for `<`, `=<`, `>` and `>=` on two
    /// lists (Erlang lexicographic order). Returns a bool
    /// expression over the `ord` temp (-1/0/1). The element-type
    /// gate runs first so refused shapes emit nothing.
    fn lower_list_ord(
        &mut self,
        op: &str,
        l: &Val,
        r: &Val,
        le: &Ty,
        re: &Ty,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        // G33: nested-list elements take the recursive static-length
        // path (muse #32855); anything else falls through to the flat
        // three-way walk below.
        if matches!(le, Ty::List(..)) || matches!(re, Ty::List(..)) {
            return self.lower_list_nest_ord(op, l, r, le, re, w);
        }
        // Element gate (PLAN §2, muse #31577): numbers, bools and
        // Bytes lower; number-vs-atom folds by term order; atoms,
        // nested lists and anything else refuse 4012 loudly.
        // Atom codes are first-appearance order, not alphabetical
        // (G27), and runtime list elements carry only codes — there
        // is no runtime code->rank table, so atom ordering cannot
        // be emitted correctly.
        let num_pair = matches!(le, Ty::I64 | Ty::F64) && matches!(re, Ty::I64 | Ty::F64);
        let bool_pair = le == &Ty::Bool && re == &Ty::Bool;
        let bytes_pair = le == &Ty::Bytes && re == &Ty::Bytes;
        let num_atom = (matches!(le, Ty::I64 | Ty::F64) && re == &Ty::Atom)
            || (le == &Ty::Atom && matches!(re, Ty::I64 | Ty::F64));
        if !(num_pair || bool_pair || bytes_pair || num_atom) {
            return Err(list_ord_refusal());
        }
        let (arr_l, len_l) = match &l.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_ord_refusal()),
        };
        let (arr_r, len_r) = match &r.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_ord_refusal()),
        };
        let arr_l = self.materialize(&arr_l, w);
        let arr_r = self.materialize(&arr_r, w);
        let len_l = self.materialize(&len_l, w);
        let len_r = self.materialize(&len_r, w);
        let ord = self.tmp();
        w.w(&format!("let {} = 0;", ord));
        let idx = self.tmp();
        w.w(&format!("let {} = 0;", idx));
        // min_len via an if-statement (the while condition then
        // keeps the t01-proven single-&& shape).
        let min_len = self.tmp();
        w.w(&format!("let {} = {};", min_len, len_l));
        w.open(&format!("if {} < {}", len_r, len_l));
        w.w(&format!("{} = {};", min_len, len_r));
        w.close();
        w.open(&format!(
            "while {} == 0 && {} < {}",
            ord, idx, min_len
        ));
        self.list_elem_ord(
            le,
            re,
            &format!("{}[{}]", arr_l, idx),
            &format!("{}[{}]", arr_r, idx),
            &ord,
            w,
        )?;
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        // Prefix rule: if the loop ran out on the shorter list, the
        // shorter list is smaller; equal lengths with no differing
        // element leave ord at 0.
        w.open(&format!("if {} == 0", ord));
        w.open(&format!("if {} < {}", len_l, len_r));
        w.w(&format!("{} = -1;", ord));
        w.close();
        w.open(&format!("if {} > {}", len_l, len_r));
        w.w(&format!("{} = 1;", ord));
        w.close();
        w.close();
        let code = match op {
            "<" => format!("({} < 0)", ord),
            "=<" | "<=" => format!("({} <= 0)", ord),
            ">" => format!("({} > 0)", ord),
            ">=" => format!("({} >= 0)", ord),
            _ => return Err(list_refusal()),
        };
        Ok(Val::new(Code::Str(code), Ty::Bool, None))
    }

    /// One element-pair three-way step: emit if-statements that set
    /// `ord` to -1/1 on the first differing element, and leave it
    /// at 0 while elements compare equal. The caller guarantees the
    /// element-type gate already passed.
    pub(crate) fn list_elem_ord(
        &self,
        le: &Ty,
        re: &Ty,
        lc: &str,
        rc: &str,
        ord: &str,
        w: &mut Writer,
    ) -> Result<(), Refusal> {
        // Both numbers: coerce to the common type, then < / >.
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
            w.open(&format!(
                "if ({} < {})",
                lv.code.as_str(),
                rv.code.as_str()
            ));
            w.w(&format!("{} = -1;", ord));
            w.close();
            w.open(&format!(
                "if ({} > {})",
                lv.code.as_str(),
                rv.code.as_str()
            ));
            w.w(&format!("{} = 1;", ord));
            w.close();
            return Ok(());
        }
        // Both bools: false < true.
        if le == &Ty::Bool && re == &Ty::Bool {
            w.open(&format!("if (!{} && {})", lc, rc));
            w.w(&format!("{} = -1;", ord));
            w.close();
            w.open(&format!("if ({} && !{})", lc, rc));
            w.w(&format!("{} = 1;", ord));
            w.close();
            return Ok(());
        }
        // Both Bytes: bytes_cmp is byte-wise lexicographic with the
        // shorter prefix first (sla_std/bytes.sla §204) — the Erlang
        // binary order. DEF-BYTES-ARR (plugin 87b451bc, G31) fixed the
        // base array payload defect (G28 t21–t23); see census probe
        // q_list_eq_bytes_ord.
        if le == &Ty::Bytes && re == &Ty::Bytes {
            w.open(&format!("if (bytes_cmp(&{}, &{}) < 0)", lc, rc));
            w.w(&format!("{} = -1;", ord));
            w.close();
            w.open(&format!("if (bytes_cmp(&{}, &{}) > 0)", lc, rc));
            w.w(&format!("{} = 1;", ord));
            w.close();
            return Ok(());
        }
        // Number vs atom: always differs (Erlang term order:
        // number < atom), so the first compared element decides.
        if matches!(le, Ty::I64 | Ty::F64) && re == &Ty::Atom {
            w.w(&format!("{} = -1;", ord));
            return Ok(());
        }
        if le == &Ty::Atom && matches!(re, Ty::I64 | Ty::F64) {
            w.w(&format!("{} = 1;", ord));
            return Ok(());
        }
        Err(list_ord_refusal())
    }


    /// Emit the length check + while loop for `=:=` / `=/=` on two
    /// lists (G30: exact equality -- numbers are NOT coerced, so
    /// `[1] =:= [1.0]` is false). Static element-type mismatches
    /// between numbers fold to a constant; F64-involved pairs refuse
    /// 4012 (a literal like `[1, 2.5]` joins to F64 at emission,
    /// so exactness is already lost -- see neg_str_exact_mixed).
    /// Nested-list elements refuse 4012, like `==`.
    fn lower_list_exact(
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
        if num_atom || num_mixed {
            let c = op == "=/=";
            return Ok(Val::new(Code::Str(c.to_string()), Ty::Bool, None));
        }
        // G32: nested-list elements take the recursive
        // static-length path (muse #32393); anything else falls
        // through to the exact element-wise loop below.
        if matches!(le, Ty::List(..)) || matches!(re, Ty::List(..)) {
            return self.lower_list_nest(true, op == "=/=", l, r, le, re, w);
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

    /// One element-pair comparison as an SLA bool expression.
    /// Mirrors the scalar arm in expr.rs for the covered element
    /// types; anything else refuses 4012.
    pub(crate) fn list_elem_cmp(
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

    /// G32: lower `==` / `/=` / `=:=` / `=/=` on two nested lists
    /// (muse #32393: static-length forms only). The shapes carry
    /// the true inner lengths; the comparison is fully unrolled
    /// (no runtime length to loop over). A refused shape emits
    /// nothing -- the shapes are derived before any statement.
    /// G34: when either operand is not a static shape, the runtime
    /// arm takes over: both operands need a threaded shape
    /// (`Val.shape`, see nest_pair), and the comparison is a
    /// runtime loop (never a static unrolling).
    fn lower_list_nest(
        &mut self,
        exact: bool,
        negate: bool,
        l: &Val,
        r: &Val,
        le: &Ty,
        re: &Ty,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        // List against a non-list element type: fold by Erlang
        // term order (a list outranks every non-list element).
        if !matches!(le, Ty::List(..)) || !matches!(re, Ty::List(..)) {
            let c = negate;
            return Ok(Val::new(Code::Str(c.to_string()), Ty::Bool, None));
        }
        // Derive both shapes before emitting any statement.
        let static_pair =
            nest_shape(l).and_then(|sl| nest_shape(r).map(|sr| (sl, sr)));
        let rt_pair = match &static_pair {
            Ok(_) => None,
            Err(_) => match (&l.shape, &r.shape) {
                (Some(sl), Some(sr))
                    if matches!(sl, RuntimeShape::List { .. })
                        && matches!(sr, RuntimeShape::List { .. }) =>
                {
                    Some((sl.clone(), sr.clone()))
                }
                _ => return Err(list_refusal()),
            },
        };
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
        if let Ok((sl, sr)) = static_pair {
            w.w(&format!("let {} = ({} == {});", res, len_l, len_r));
            self.emit_nest_cmp(exact, &arr_l, &arr_r, le, re, &sl, &sr, &res, w)?;
        } else {
            // rt_pair is Some here (else we returned above).
            let (sl, sr) = rt_pair.unwrap();
            let sl = self.resolve_shape(&sl, w);
            let sr = self.resolve_shape(&sr, w);
            w.w(&format!("let {} = true;", res));
            self.emit_nest_rt(
                exact,
                &arr_l,
                &arr_r,
                &len_l,
                &len_r,
                crate::nest_pair::shape_lens_at(&sl, 1).as_deref(),
                crate::nest_pair::shape_lens_at(&sr, 1).as_deref(),
                le,
                re,
                &sl,
                &sr,
                &res,
                w,
            )?;
        }
        let code = if negate {
            format!("(!{})", res)
        } else {
            res
        };
        Ok(Val::new(Code::Str(code), Ty::Bool, None))
    }

    /// G32: emit the recursive comparison of two nested lists
    /// whose shapes (true lengths) are known statically. `res`
    /// holds equality-so-far. Every block that indexes is
    /// guarded by `if (res)`, so an out-of-range index is never
    /// evaluated once the answer is already false. Fully
    /// unrolled: with static shapes there is no runtime length
    /// to loop over.
    fn emit_nest_cmp(
        &mut self,
        exact: bool,
        lc: &str,
        rc: &str,
        le: &Ty,
        re: &Ty,
        sl: &NestShape,
        sr: &NestShape,
        res: &str,
        w: &mut Writer,
    ) -> Result<(), Refusal> {
        let (llen, lelems) = match sl {
            NestShape::List { len, elems } => (*len, elems),
            NestShape::Scalar => return Err(list_refusal()),
        };
        let (rlen, relems) = match sr {
            NestShape::List { len, elems } => (*len, elems),
            NestShape::Scalar => return Err(list_refusal()),
        };
        // Exact equality folds provably unequal element types
        // (number vs atom, I64 vs F64) at every level.
        if exact {
            let num_atom = (matches!(le, Ty::I64 | Ty::F64) && re == &Ty::Atom)
                || (le == &Ty::Atom && matches!(re, Ty::I64 | Ty::F64));
            let num_mixed = matches!(le, Ty::I64 | Ty::F64)
                && matches!(re, Ty::I64 | Ty::F64)
                && le != re;
            if num_atom || num_mixed {
                w.w(&format!("{} = false;", res));
                return Ok(());
            }
        }
        w.open(&format!("if ({})", res));
        w.w(&format!("{} = ({} == {});", res, llen, rlen));
        w.close();
        for k in 0..llen {
            if k >= rlen {
                continue;
            }
            let lck = format!("{}[{}]", lc, k);
            let rck = format!("{}[{}]", rc, k);
            self.emit_nest_elem(exact, &lck, &rck, le, re, &lelems[k], &relems[k], res, w)?;
        }
        Ok(())
    }

    /// G32: one element-pair step of a nested comparison.
    /// Scalar pairs use the flat element arms; list pairs
    /// recurse; a list against a non-list folds false by term
    /// order (the final negation, if any, is applied by the
    /// caller). The scalar step is guarded: it indexes.
    fn emit_nest_elem(
        &mut self,
        exact: bool,
        lc: &str,
        rc: &str,
        le: &Ty,
        re: &Ty,
        sl: &NestShape,
        sr: &NestShape,
        res: &str,
        w: &mut Writer,
    ) -> Result<(), Refusal> {
        match (sl, sr) {
            (NestShape::Scalar, NestShape::Scalar) => {
                let cmp = if exact {
                    self.list_elem_exact(le, re, lc, rc)?
                } else {
                    self.list_elem_cmp(le, re, lc, rc)?
                };
                w.open(&format!("if ({})", res));
                w.w(&format!("{} = {};", res, cmp));
                w.close();
                Ok(())
            }
            (NestShape::List { .. }, NestShape::List { .. }) => {
                let (ile, ire) = match (le, re) {
                    (Ty::List(a, _), Ty::List(b, _)) => ((**a).clone(), (**b).clone()),
                    _ => return Err(list_refusal()),
                };
                self.emit_nest_cmp(exact, lc, rc, &ile, &ire, sl, sr, res, w)
            }
            // List against a non-list element: never equal.
            // A constant assignment indexes nothing, so no guard.
            _ => {
                w.w(&format!("{} = false;", res));
                Ok(())
            }
        }
    }
}
