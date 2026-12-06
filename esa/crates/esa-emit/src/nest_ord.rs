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
//! 4012 (nest_shape error; G35 adds the runtime arm);
//! atom-element ordering on literal/var forms is implemented (G37,
//! statik rank expansion); param/mk forms take the module-universe
//! fallback (G40, at most 8 atoms). The outer
//! prefix rule uses the
//! runtime Pair lengths (as in the flat walk); inner prefix rules
//! use the static shape lengths, which are exact for the admitted
//! forms.
//!
//! G35 (muse #33731): direct forms take the runtime arm
//! (emit_nest_ord_rt) instead of refusing: when the static shape
//! fails, the G34 runtime shapes (Pair threading) supply the true
//! inner lengths and the walk runs in `while ord == 0` loops with
//! `lens[i]` as the inner length. The static arm is untouched.
//!
//! G37 (muse #34344 (a)): atom-element ordering on literal/var
//! forms is implemented — the entry computes the statik rank
//! expansion (atom_ord_pairs) once and threads it to every scalar
//! step. G40: param/mk forms take the module-universe fallback
//! in atom_ord_pairs (at most 8 atoms); beyond that they still
//! refuse 4012.
use crate::list_eq::list_ord_refusal;
use crate::nest_shape::{NestShape, nest_shape};
use crate::{Translator, Writer};
use esa_ast::{Code, Refusal, RuntimeShape, Ty, Val};

impl Translator {
    /// G33: entry from list_eq::lower_list_ord when either element
    /// type is a List. Returns a bool expression over the `ord` temp
    /// (-1/0/1), like the flat walk. G35: static shapes first; when
    /// they fail, the G34 runtime shapes drive the runtime arm.
    pub(crate) fn lower_list_nest_ord(
        &mut self,
        op: &str,
        l: &Val,
        r: &Val,
        le: &Ty,
        re: &Ty,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        // List against a non-list element type: fold by Erlang term
        // order (a list outranks every non-list element except a
        // bitstring, which outranks lists).
        if !crate::nest_pair::is_listish(le) || !crate::nest_pair::is_listish(re) {
            let left_is_list = crate::nest_pair::is_listish(le);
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
        // Static arm first (G33 behavior unchanged); when it fails,
        // the G34 runtime shapes take over (same shape-source order
        // as list_eq::lower_list_nest).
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
                _ => return Err(list_ord_refusal()),
            },
        };
        // G37: the atom-order context, before any emission: a
        // refused expansion (atoms present but not statically
        // rankable) emits nothing. Number-only operands get an empty
        // expansion, which the scalar steps ignore.
        let atom_pairs = self
            .atom_ord_pairs(l, r, atoms)
            .ok_or_else(list_ord_refusal)?;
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
        if let Ok((sl, sr)) = static_pair {
            self.emit_nest_ord(
                &arr_l,
                &arr_r,
                le,
                re,
                &sl,
                &sr,
                &ord,
                w,
                Some(atom_pairs.as_slice()),
            )?;
        } else {
            // rt_pair is Some here (else we returned above).
            let (sl, sr) = rt_pair.unwrap();
            let sl = self.resolve_shape(&sl, w);
            let sr = self.resolve_shape(&sr, w);
            self.emit_nest_ord_rt(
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
                &ord,
                w,
                Some(atom_pairs.as_slice()),
            )?;
        }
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

    /// G35: emit the runtime ordering walk of two nested lists
    /// whose shapes (`sl`, `sr`) carry the true inner lengths.
    /// `ord` holds the three-way result so far. `ll`/`lr` are this
    /// level's length codes; `lens_l`/`lens_r` are the arrays
    /// holding this level's elements' lengths (`None` when the
    /// elements are scalars). Element pairs compare in a
    /// `while ord == 0 && i < min_len` loop (the flat-path form);
    /// list elements recurse per runtime index with `lens[i]` as
    /// the inner length. Every level ends with its own prefix rule
    /// (guarded by `ord == 0`). No static unrolling anywhere in
    /// this arm.
    fn emit_nest_ord_rt(
        &mut self,
        lc: &str,
        rc: &str,
        ll: &str,
        lr: &str,
        lens_l: Option<&str>,
        lens_r: Option<&str>,
        le: &Ty,
        re: &Ty,
        sl: &RuntimeShape,
        sr: &RuntimeShape,
        ord: &str,
        w: &mut Writer,
        atom_pairs: Option<&[(i64, i64)]>,
    ) -> Result<(), Refusal> {
        // min_len via an if-statement (the flat walk's form).
        let min_len = self.tmp();
        w.w(&format!("let {} = {};", min_len, ll));
        w.open(&format!("if {} < {}", lr, ll));
        w.w(&format!("{} = {};", min_len, lr));
        w.close();
        let (sl_elem, sr_elem) = match (sl, sr) {
            (
                RuntimeShape::List { elem: a, .. },
                RuntimeShape::List { elem: b, .. },
            ) => (a.as_ref(), b.as_ref()),
            _ => return Err(list_ord_refusal()),
        };
        match (sl_elem, sr_elem) {
            (RuntimeShape::Scalar, RuntimeShape::Scalar) => {
                let idx = self.tmp();
                w.w(&format!("let {} = 0;", idx));
                w.open(&format!("while {} == 0 && {} < {}", ord, idx, min_len));
                self.list_elem_ord(
                    le,
                    re,
                    &format!("{}[{}]", lc, idx),
                    &format!("{}[{}]", rc, idx),
                    ord,
                    w,
                    atom_pairs,
                )?;
                w.w(&format!("{} = {} + 1;", idx, idx));
                w.close_nosemi();
            }
            (RuntimeShape::List { .. }, RuntimeShape::List { .. }) => {
                let (ile, ire) = match (le, re) {
                    (Ty::List(a, _), Ty::List(b, _)) => ((**a).clone(), (**b).clone()),
                    _ => return Err(list_ord_refusal()),
                };
                let lens_l = lens_l.ok_or_else(list_ord_refusal)?;
                let lens_r = lens_r.ok_or_else(list_ord_refusal)?;
                let (clens_l, clens_r) = match (sl_elem, sr_elem) {
                    (
                        RuntimeShape::List { lens: a, .. },
                        RuntimeShape::List { lens: b, .. },
                    ) => (a.clone(), b.clone()),
                    _ => unreachable!(),
                };
                let idx = self.tmp();
                w.w(&format!("let {} = 0;", idx));
                w.open(&format!("while {} == 0 && {} < {}", ord, idx, min_len));
                let lci = format!("{}[{}]", lc, idx);
                let rci = format!("{}[{}]", rc, idx);
                let ill = format!("{}[{}]", lens_l, idx);
                let ilr = format!("{}[{}]", lens_r, idx);
                let nlens_l = clens_l.map(|base| format!("{}[{}]", base, idx));
                let nlens_r = clens_r.map(|base| format!("{}[{}]", base, idx));
                self.emit_nest_ord_rt(
                    &lci,
                    &rci,
                    &ill,
                    &ilr,
                    nlens_l.as_deref(),
                    nlens_r.as_deref(),
                    &ile,
                    &ire,
                    sl_elem,
                    sr_elem,
                    ord,
                    w,
                    atom_pairs,
                )?;
                w.w(&format!("{} = {} + 1;", idx, idx));
                w.close_nosemi();
            }
            // List against a non-list element: fold by term order,
            // but only when there is an element pair to fold (an
            // empty side falls through to the prefix rule below).
            (RuntimeShape::List { .. }, RuntimeShape::Scalar) => {
                let v = if matches!(re, Ty::Bytes) { -1 } else { 1 };
                w.open(&format!("if ({} == 0)", ord));
                w.open(&format!("if ({} > 0)", min_len));
                w.w(&format!("{} = {};", ord, v));
                w.close();
                w.close();
            }
            (RuntimeShape::Scalar, RuntimeShape::List { .. }) => {
                let v = if matches!(le, Ty::Bytes) { 1 } else { -1 };
                w.open(&format!("if ({} == 0)", ord));
                w.open(&format!("if ({} > 0)", min_len));
                w.w(&format!("{} = {};", ord, v));
                w.close();
                w.close();
            }
        }
        // Prefix rule (this level): runs only while ord is still 0.
        self.emit_ord_prefix(ll, lr, ord, w);
        Ok(())
    }

    /// G35: this level's prefix rule — the shorter list is smaller
    /// once all shared elements compare equal. Guarded by
    /// `ord == 0`, like the static arm.
    fn emit_ord_prefix(&self, ll: &str, lr: &str, ord: &str, w: &mut Writer) {
        w.open(&format!("if ({} == 0)", ord));
        w.open(&format!("if ({} < {})", ll, lr));
        w.w(&format!("{} = -1;", ord));
        w.close();
        w.open(&format!("if ({} > {})", ll, lr));
        w.w(&format!("{} = 1;", ord));
        w.close();
        w.close();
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
        atom_pairs: Option<&[(i64, i64)]>,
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
            self.emit_nest_ord_elem(
                &lck, &rck, le, re, &lelems[k], &relems[k], ord, w, atom_pairs,
            )?;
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
        atom_pairs: Option<&[(i64, i64)]>,
    ) -> Result<(), Refusal> {
        match (sl, sr) {
            (NestShape::Scalar, NestShape::Scalar) => {
                w.open(&format!("if ({} == 0)", ord));
                self.list_elem_ord(le, re, lc, rc, ord, w, atom_pairs)?;
                w.close();
                Ok(())
            }
            (NestShape::List { .. }, NestShape::List { .. }) => {
                let (ile, ire) = match (le, re) {
                    (Ty::List(a, _), Ty::List(b, _)) => ((**a).clone(), (**b).clone()),
                    _ => return Err(list_ord_refusal()),
                };
                w.open(&format!("if ({} == 0)", ord));
                self.emit_nest_ord(lc, rc, &ile, &ire, sl, sr, ord, w, atom_pairs)?;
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
