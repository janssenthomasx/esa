//! G33: nested-list ordering (`<`, `=<`, `>`, `>=`) — static-length
//! forms only (muse #32855; scope per #32393, same boundary as G32
//! equality). Mirrors the G32 equality path (list_eq::lower_list_nest):
//! shapes come from nest_shape before any emission, so a refused
//! shape emits nothing; the walk is fully unrolled per static index
//! with `if (ord == 0)` guards (the same early-exit semantics as the
//! flat while loop in lower_list_ord); scalar pairs go through
//! list_elem_ord; a list against a non-list element folds by Erlang
//! term order (list outranks every non-list element except a
//! bitstring, which outranks lists). mk/param/var direct forms refuse
//! 4012 (nest_shape error); atom-element ordering refuses 4012
//! (list_elem_ord has no atom arm). The outer prefix rule uses the
//! runtime Pair lengths (as in the flat walk); inner prefix rules
//! use the static shape lengths, which are exact for the admitted
//! forms.
use crate::list_eq::list_ord_refusal;
use crate::nest_shape::{NestShape, nest_shape};
use crate::{Translator, Writer};
use esa_ast::{Code, Refusal, Ty, Val};

impl Translator {
    /// G33: entry from list_eq::lower_list_ord when either element
    /// type is a List. Returns a bool expression over the `ord` temp
    /// (-1/0/1), like the flat walk.
    pub(crate) fn lower_list_nest_ord(
        &mut self,
        op: &str,
        l: &Val,
        r: &Val,
        le: &Ty,
        re: &Ty,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        // List against a non-list element type: fold by Erlang term
        // order (a list outranks every non-list element except a
        // bitstring, which outranks lists).
        if !matches!(le, Ty::List(..)) || !matches!(re, Ty::List(..)) {
            let left_is_list = matches!(le, Ty::List(..));
            let other = if left_is_list { re } else { le };
            let ord_val = match (left_is_list, matches!(other, Ty::Bytes)) {
                (true, false) => 1,
                (true, true) => -1,
                (false, false) => -1,
                (false, true) => 1,
            };
            let c = match op {
                "<" => ord_val < 0,
                "=<" | "<=" => ord_val <= 0,
                ">" => ord_val > 0,
                ">=" => ord_val >= 0,
                _ => return Err(list_ord_refusal()),
            };
            return Ok(Val::new(Code::Str(c.to_string()), Ty::Bool, None));
        }
        // Shapes before any emission: a refused shape emits nothing.
        let sl = nest_shape(l).map_err(|_| list_ord_refusal())?;
        let sr = nest_shape(r).map_err(|_| list_ord_refusal())?;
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
        self.emit_nest_ord(&arr_l, &arr_r, le, re, &sl, &sr, &ord, w)?;
        // Prefix rule (outer level): runtime outer lengths, as in
        // the flat walk. Runs only while ord is still 0.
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
            _ => return Err(list_ord_refusal()),
        };
        Ok(Val::new(Code::Str(code), Ty::Bool, None))
    }

    /// G33: emit the recursive ordering walk of two nested lists
    /// whose shapes (true lengths) are known statically. `ord`
    /// holds the three-way result so far. Every step is guarded by
    /// `if (ord == 0)` (the unrolled equivalent of the flat walk's
    /// `while ord == 0` condition), so a decided result is never
    /// overwritten. Fully unrolled: with static shapes there is no
    /// runtime length to loop over.
    fn emit_nest_ord(
        &mut self,
        lc: &str,
        rc: &str,
        le: &Ty,
        re: &Ty,
        sl: &NestShape,
        sr: &NestShape,
        ord: &str,
        w: &mut Writer,
    ) -> Result<(), Refusal> {
        let (llen, lelems) = match sl {
            NestShape::List { len, elems } => (*len, elems),
            NestShape::Scalar => return Err(list_ord_refusal()),
        };
        let (rlen, relems) = match sr {
            NestShape::List { len, elems } => (*len, elems),
            NestShape::Scalar => return Err(list_ord_refusal()),
        };
        for k in 0..llen {
            if k >= rlen {
                continue;
            }
            let lck = format!("{}[{}]", lc, k);
            let rck = format!("{}[{}]", rc, k);
            self.emit_nest_ord_elem(&lck, &rck, le, re, &lelems[k], &relems[k], ord, w)?;
        }
        // Prefix rule (this level): static shape lengths are exact
        // for the admitted forms. Runs only while ord is still 0.
        w.open(&format!("if ({} == 0)", ord));
        w.open(&format!("if ({} < {})", llen, rlen));
        w.w(&format!("{} = -1;", ord));
        w.close();
        w.open(&format!("if ({} > {})", llen, rlen));
        w.w(&format!("{} = 1;", ord));
        w.close();
        w.close();
        Ok(())
    }

    /// G33: one element-pair step of a nested ordering walk.
    /// Scalar pairs use the flat ordering arm; list pairs recurse;
    /// a list against a non-list element folds by term order.
    /// Every step is guarded by `if (ord == 0)`: unlike G32's
    /// equality `res = false` (idempotent), an ordering assignment
    /// must not overwrite an already-decided result.
    fn emit_nest_ord_elem(
        &mut self,
        lc: &str,
        rc: &str,
        le: &Ty,
        re: &Ty,
        sl: &NestShape,
        sr: &NestShape,
        ord: &str,
        w: &mut Writer,
    ) -> Result<(), Refusal> {
        match (sl, sr) {
            (NestShape::Scalar, NestShape::Scalar) => {
                w.open(&format!("if ({} == 0)", ord));
                self.list_elem_ord(le, re, lc, rc, ord, w)?;
                w.close();
                Ok(())
            }
            (NestShape::List { .. }, NestShape::List { .. }) => {
                let (ile, ire) = match (le, re) {
                    (Ty::List(a, _), Ty::List(b, _)) => ((**a).clone(), (**b).clone()),
                    _ => return Err(list_ord_refusal()),
                };
                w.open(&format!("if ({} == 0)", ord));
                self.emit_nest_ord(lc, rc, &ile, &ire, sl, sr, ord, w)?;
                w.close();
                Ok(())
            }
            // List against a non-list element: fold by term order.
            // A list outranks every non-list element except a
            // bitstring (Bytes), which outranks lists.
            (NestShape::List { .. }, NestShape::Scalar) => {
                let v = if matches!(re, Ty::Bytes) { -1 } else { 1 };
                w.open(&format!("if ({} == 0)", ord));
                w.w(&format!("{} = {};", ord, v));
                w.close();
                Ok(())
            }
            (NestShape::Scalar, NestShape::List { .. }) => {
                let v = if matches!(le, Ty::Bytes) { 1 } else { -1 };
                w.open(&format!("if ({} == 0)", ord));
                w.w(&format!("{} = {};", ord, v));
                w.close();
                Ok(())
            }
        }
    }
}
