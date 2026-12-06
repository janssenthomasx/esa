//! G42 (A1): hetero-vs-uniform list ordering (`<`, `=<`, `>`, `>=`).
//!
//! A flat hetero list (per-position `Atom | I64` types, a flat i64
//! array) orders against a uniform list lexicographically, per
//! position, exactly like the uniform walk in lower_list_ord -- but
//! the walk is unrolled (the hetero length is static) and the other
//! side's length is runtime, so each step is guarded by
//! `if (ord == 0 && k < uni_len)`: a decided position is never
//! overwritten and the uniform array is never read past its runtime
//! length. The prefix rule compares the static hetero length
//! against the uniform runtime length. The element gate is the
//! same five arms as lower_list_ord (numbers, number-vs-atom,
//! atom-vs-atom); anything else refuses 4012 before emitting.
//! This supersedes the G39 note in list_elem_ord ("a hetero list
//! against a uniform list refuses ... no exact per-position walk
//! exists") for ordering. Hetero-vs-hetero ordering and hetero
//! equality are NOT taken here (still refuse 4012 -- registered
//! remainders).
use crate::list_eq::{list_ord_refusal, list_refusal};
use crate::{Translator, Writer};
use esa_ast::{Code, Refusal, Ty, Val};

impl Translator {
    pub(crate) fn lower_hetero_uni_ord(
        &mut self,
        op: &str,
        l: &Val,
        r: &Val,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        // Ordering only: equality/exactness on a hetero operand
        // keeps the pre-G42 refusal (same code and message).
        if !matches!(op, "<" | "=<" | "<=" | ">" | ">=") {
            return Err(list_refusal());
        }
        // Exactly one hetero side; the other must be a plain
        // uniform list.
        let (h, h_tys, u, u_elem, hetero_left) = match (&l.ty, &r.ty) {
            (Ty::HeteroList(tys), Ty::List(e, _)) => {
                (l, tys.clone(), r, (**e).clone(), true)
            }
            (Ty::List(e, _), Ty::HeteroList(tys)) => {
                (r, tys.clone(), l, (**e).clone(), false)
            }
            _ => return Err(list_ord_refusal()),
        };
        // Element gate first (same arms as lower_list_ord), so a
        // refused shape emits nothing.
        let mut need_pairs = false;
        for ht in &h_tys {
            let num_pair = matches!(ht, Ty::I64 | Ty::F64)
                && matches!(&u_elem, Ty::I64 | Ty::F64);
            let num_atom = (matches!(ht, Ty::I64 | Ty::F64) && u_elem == Ty::Atom)
                || (ht == &Ty::Atom && matches!(&u_elem, Ty::I64 | Ty::F64));
            let atom_pair = ht == &Ty::Atom && u_elem == Ty::Atom;
            if atom_pair {
                need_pairs = true;
            }
            if !(num_pair || num_atom || atom_pair) {
                return Err(list_ord_refusal());
            }
        }
        let atom_pairs = if need_pairs {
            Some(
                self.atom_ord_pairs(l, r, atoms)
                    .ok_or_else(list_ord_refusal)?,
            )
        } else {
            None
        };
        let (h_arr, h_len) = match &h.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_ord_refusal()),
        };
        let (u_arr, u_len) = match &u.code {
            Code::Pair(a, ln) => (a.clone(), ln.clone()),
            _ => return Err(list_ord_refusal()),
        };
        let h_arr = self.materialize(&h_arr, w);
        let u_arr = self.materialize(&u_arr, w);
        let h_len = self.materialize(&h_len, w);
        let u_len = self.materialize(&u_len, w);
        let ord = self.tmp();
        w.w(&format!("let {} = 0;", ord));
        // Unrolled walk: one guarded step per hetero position.
        for (k, ht) in h_tys.iter().enumerate() {
            let (lc, rc, le, re) = if hetero_left {
                (
                    format!("{}[{}]", h_arr, k),
                    format!("{}[{}]", u_arr, k),
                    ht.clone(),
                    u_elem.clone(),
                )
            } else {
                (
                    format!("{}[{}]", u_arr, k),
                    format!("{}[{}]", h_arr, k),
                    u_elem.clone(),
                    ht.clone(),
                )
            };
            w.open(&format!("if ({} == 0 && {} < {})", ord, k, u_len));
            self.list_elem_ord(&le, &re, &lc, &rc, &ord, w, atom_pairs.as_deref())?;
            w.close();
        }
        // Prefix rule: the shorter list is smaller. The hetero
        // length is static, the uniform length is runtime; compare
        // the LEFT length against the RIGHT length, whichever side
        // is hetero ([a] < [a, 1] is true only when the rule reads
        // left < right, not hetero < uniform).
        let (len_l, len_r) = if hetero_left {
            (h_len, u_len)
        } else {
            (u_len, h_len)
        };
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
}
