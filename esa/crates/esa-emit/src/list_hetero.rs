//! Heterogeneous-list comparison (G38 B1: split out of list_eq.rs --
//! 700-line file cap). A hetero list is a fixed-length list whose
//! positions have distinct types; it compares per position.
use crate::list_eq::list_refusal;
use crate::{Translator, Writer};
use esa_ast::{Refusal, Ty};

impl Translator {
    /// G38 (B1): compare one pair of hetero-list elements (or a
    /// hetero list against a uniform list). A hetero list is a
    /// fixed-length list whose positions have distinct types; it
    /// compares per position, recursing for a hetero position. A
    /// hetero list against a uniform list of a concrete element
    /// type is always unequal (the hetero list holds both an Atom
    /// and an I64 position by construction, so some position
    /// disagrees with any single uniform type) -- fold false. An
    /// Unknown (or other unprovable) counterpart refuses loudly,
    /// as today. `res` holds equality-so-far; every step is
    /// guarded by `if (res)`.
    pub(crate) fn emit_hetero_cmp(
        &mut self,
        exact: bool,
        lc: &str,
        rc: &str,
        le: &Ty,
        re: &Ty,
        res: &str,
        w: &mut Writer,
    ) -> Result<(), Refusal> {
        match (le, re) {
            (Ty::HeteroList(lts), Ty::HeteroList(rts)) => {
                if lts.len() != rts.len() {
                    w.w(&format!("{} = false;", res));
                    return Ok(());
                }
                for k in 0..lts.len() {
                    let lck = format!("{}[{}]", lc, k);
                    let rck = format!("{}[{}]", rc, k);
                    let (lt, rt) = (&lts[k], &rts[k]);
                    if matches!(lt, Ty::HeteroList(_))
                        || matches!(rt, Ty::HeteroList(_))
                    {
                        w.open(&format!("if ({})", res));
                        self.emit_hetero_cmp(exact, &lck, &rck, lt, rt, res, w)?;
                        w.close();
                    } else {
                        let cmp = if exact {
                            self.list_elem_exact(lt, rt, &lck, &rck)?
                        } else {
                            self.list_elem_cmp(lt, rt, &lck, &rck)?
                        };
                        w.open(&format!("if ({})", res));
                        w.w(&format!("{} = {};", res, cmp));
                        w.close();
                    }
                }
                Ok(())
            }
            (Ty::HeteroList(_), Ty::List(e, _))
            | (Ty::List(e, _), Ty::HeteroList(_))
                if **e != Ty::Unknown =>
            {
                w.w(&format!("{} = false;", res));
                Ok(())
            }
            _ => Err(list_refusal()),
        }
    }
}
