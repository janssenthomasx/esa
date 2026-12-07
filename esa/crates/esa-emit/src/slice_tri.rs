//! Tri return-triple comparison (G46) — split out of the Dual
//! comparison in slice_mat.rs (700-line file cap).
use crate::{Translator, Writer};
use esa_ast::{Code, Refusal, Ty, Val};

impl Translator {
    /// Whether a value is a Tri return triple (a call result
    /// typed Struct(<Fn>Out) with the triple fields {is_int,
    /// i, f}).
    pub(crate) fn is_tri_out(&self, v: &Val) -> bool {
        matches!(&v.ty, Ty::Struct(s) if self.tri_out_structs.iter().any(|n| n == s))
    }

    /// G46: comparison on a Tri return triple. == / /= / =:= /
    /// =/= compare by the fields: a Tri equals an int exactly
    /// when it is the int form and its i slot matches (== coerces
    /// int/float by value; =:= is exact); it equals a float
    /// exactly when it is the float form and its f slot matches;
    /// it equals an atom exactly when it is the atom form and its
    /// i slot is the atom's code (atom codes start at 1, never 0,
    /// so the float form, i == 0, never matches); two Tris are
    /// equal exactly when their flags and slots all match. Against
    /// any other type a Tri is never equal (Erlang term order). A
    /// Bool other side refuses 4012 (its code is a bool literal,
    /// not an atom code). Ordering (<, >, =<, >=) refuses 4012:
    /// no case exercises Tri ordering, and the Dual ordering
    /// expansion does not apply to the Tri triple (is_int flag,
    /// three forms). A mixed Dual/Tri comparison refuses 4012.
    /// A pure-trace Ty::Tri operand still refuses 4012 in expr.rs.
    pub fn lower_tri_struct_comparison(
        &mut self,
        op: &str,
        l: Val,
        r: Val,
        _w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let trimmed = op.trim();
        if matches!(trimmed, "<" | ">" | "=<" | ">=") {
            return Err(Refusal::new(
                "4012",
                "ordering comparison on tri return value not supported".to_string(),
            ));
        }
        if !matches!(trimmed, "==" | "/=" | "=:=" | "=/=") {
            return Err(Refusal::new(
                "4012",
                "comparison on tri return value not supported".to_string(),
            ));
        }
        let exact = matches!(trimmed, "=:=" | "=/=");
        let negated = matches!(trimmed, "/=" | "=/=");
        let is_tri = |v: &Val| self.is_tri_out(v);
        let is_dual = |v: &Val| {
            matches!(&v.ty, Ty::Struct(s) if self.dual_out_structs.iter().any(|n| n == s))
        };
        if (is_tri(&l) && is_dual(&r)) || (is_dual(&l) && is_tri(&r)) {
            return Err(Refusal::new(
                "4012",
                "comparison between dual and tri return values not supported".to_string(),
            ));
        }
        if is_tri(&l) && is_tri(&r) {
            let eq = format!(
                "({}.is_int == {}.is_int && {}.i == {}.i && {}.f == {}.f)",
                l.code.as_str(),
                r.code.as_str(),
                l.code.as_str(),
                r.code.as_str(),
                l.code.as_str(),
                r.code.as_str()
            );
            let code = if negated {
                format!("(!{})", eq)
            } else {
                format!("({})", eq)
            };
            return Ok(Val::new(Code::Str(code), Ty::Bool, None));
        }
        let (d, other) = if is_tri(&l) { (l, r) } else { (r, l) };
        let dc = d.code.as_str();
        let eq = match &other.ty {
            Ty::F64 => {
                if exact {
                    format!(
                        "(!{}.is_int && {}.i == 0 && {}.f == {})",
                        dc,
                        dc,
                        dc,
                        other.code.as_str()
                    )
                } else {
                    format!(
                        "(({}.is_int && ({}.i as f64) == {}) || (!{}.is_int && {}.i == 0 && {}.f == {}))",
                        dc,
                        dc,
                        other.code.as_str(),
                        dc,
                        dc,
                        dc,
                        other.code.as_str()
                    )
                }
            }
            Ty::I64 => {
                if exact {
                    format!("({}.is_int && {}.i == {})", dc, dc, other.code.as_str())
                } else {
                    format!(
                        "(({}.is_int && {}.i == {}) || (!{}.is_int && {}.i == 0 && {}.f == ({} as f64)))",
                        dc,
                        dc,
                        other.code.as_str(),
                        dc,
                        dc,
                        dc,
                        other.code.as_str()
                    )
                }
            }
            Ty::Atom => {
                format!("(!{}.is_int && {}.i == {})", dc, dc, other.code.as_str())
            }
            Ty::Bool => {
                return Err(Refusal::new(
                    "4012",
                    "comparison between tri return value and boolean not supported"
                        .to_string(),
                ));
            }
            _ => "false".to_string(),
        };
        let code = if negated {
            format!("(!{})", eq)
        } else {
            format!("({})", eq)
        };
        Ok(Val::new(Code::Str(code), Ty::Bool, None))
    }
}
