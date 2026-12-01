//! Runtime list cons (G11 Item 3) — split out of expr.rs (700-line file cap).
use crate::expr::VEnv;
use crate::{Translator, Writer};
use esa_ast::{Code, Node, Refusal, Ty, Val};
use esa_ast::ty::join_types;

impl Translator {

    /// Runtime list cons (G11 Item 3): `[H1, .., Hk | Tail]` where
    /// the tail is not statically known. Allocate a zero-filled array
    /// of the wanted size (or heads + tail static size when there is
    /// no want), write the heads, then while-copy the tail elements
    /// in — the same array-index-assignment pattern the lists.rs
    /// map/filter driver uses. The result is a (array, length) pair
    /// whose length is `k + tail_len` at runtime. The wanted size
    /// always suffices: it is the trace's max observed size for this
    /// value, so the true runtime length never exceeds it. Element
    /// types must be scalar (a struct/tuple element has no array
    /// representation); anything else refuses 4012 loudly.
    pub(crate) fn lower_runtime_cons(
        &mut self,
        items: &[Node],
        tail_node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
        want: Option<&Ty>,
    ) -> Result<Val, Refusal> {
        let tv = self.lower_expr(tail_node, env, w, atoms, None)?;
        let (tail_arr, tail_len) = match &tv.code {
            Code::Pair(a, l) => (a.clone(), l.clone()),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "cons onto non-list value".to_string(),
                ))
            }
        };
        let (tail_et, tail_n) = match &tv.ty {
            Ty::List(e, n) => ((**e).clone(), *n),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "cons onto non-list value".to_string(),
                ))
            }
        };
        let mut head: Vec<Val> = Vec::new();
        for x in items {
            head.push(self.lower_expr(x, env, w, atoms, None)?);
        }
        let mut et = Ty::Unknown;
        for h in &head {
            et = join_types(&et, &h.ty)?;
        }
        et = join_types(&et, &tail_et)?;
        if !matches!(et, Ty::I64 | Ty::F64 | Ty::Bool | Ty::Atom) {
            return Err(Refusal::new(
                "4012",
                "runtime cons with non-scalar element type".to_string(),
            ));
        }
        let h = head.len();
        let wsize: usize = match want {
            Some(Ty::List(_, wn)) => *wn,
            _ => h + tail_n,
        };
        if wsize < h {
            return Err(Refusal::new(
                "4012",
                "cons target smaller than head".to_string(),
            ));
        }
        let out = self.tmp();
        let zero = self.zero_lit(&et);
        let zeros: Vec<String> = (0..wsize).map(|_| zero.clone()).collect();
        w.w(&format!("let {} = [{}];", out, zeros.join(", ")));
        for (i, hv) in head.iter().enumerate() {
            let hv = self.coerce(hv, &et)?;
            w.w(&format!("{}[{}] = {};", out, i, hv.code.as_str()));
        }
        let idx = self.tmp();
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} < {}", idx, tail_len));
        w.w(&format!("{}[{} + {}] = {}[{}];", out, h, idx, tail_arr, idx));
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        let len_code = if h == 0 {
            tail_len
        } else {
            format!("({} + {})", h, tail_len)
        };
        Ok(Val::new(
            Code::Pair(out, len_code),
            Ty::List(Box::new(et), wsize),
            None,
        ))
    }

}
