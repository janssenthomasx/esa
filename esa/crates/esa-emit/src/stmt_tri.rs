//! Tri return-struct builder (G46) — split out of stmt.rs
//! (700-line file cap).
use crate::{Translator, Writer};
use esa_ast::{Code, FnInfo, Refusal, Ty, Val};

impl Translator {
    /// Build the out-struct triple {is_int, i, f} for a Tri
    /// return (G46) from a lowered scalar value. A Tri value
    /// forwards its istr_ flag and slots as-is; an Int literal
    /// is (true, v, 0.0), a Float literal (false, 0, v), an
    /// Atom literal (false, code, 0.0); a Bool value is an atom
    /// (true/false) and converts to its atom code via the G19
    /// temp-plus-if pattern (mirror of the Dual builder).
    /// Anything else refuses 4011 — a Tri return cannot carry
    /// it (a struct-carried Tri value, e.g. a chained Tri
    /// call, keeps the refusal, same limitation as Dual in
    /// G25: the triple must be built, not re-wrapped).
    pub(crate) fn build_tri_return_struct(
        &mut self,
        v: &Val,
        info: &FnInfo,
        w: &mut Writer,
    ) -> Result<String, Refusal> {
        let out_name = info.out_struct.clone().ok_or_else(|| {
            Refusal::new("4012", "tri return without out struct".to_string())
        })?;
        if v.ty == Ty::Bool {
            let tc = self.atom_code_global("true");
            let fc = self.atom_code_global("false");
            let t = self.tmp();
            w.w(&format!("let {} = {};", t, fc));
            w.open(&format!("if {}", v.code.as_str()));
            w.w(&format!("{} = {};", t, tc));
            w.close();
            return Ok(format!(
                "{} {{ is_int: false, i: {}, f: 0.0 }}",
                out_name, t
            ));
        }
        let (flag, i, f) = match &v.ty {
            Ty::I64 => (
                "true".to_string(),
                v.code.as_str().to_string(),
                "0.0".to_string(),
            ),
            Ty::F64 => (
                "false".to_string(),
                "0".to_string(),
                v.code.as_str().to_string(),
            ),
            Ty::Atom => (
                "false".to_string(),
                v.code.as_str().to_string(),
                "0.0".to_string(),
            ),
            Ty::Tri => {
                // A Tri value returns as the out-struct triple
                // as-is — the flag is istr_ with the int/float
                // slots; only an istr_ flag qualifies, any other
                // Tri form keeps the 4011 refusal below.
                let Code::Str(flag) = &v.code else {
                    return Err(Refusal::new(
                        "4011",
                        format!("cannot return {:?} as tri value", v.ty),
                    ));
                };
                let Some(nm) = flag.strip_prefix("istr_") else {
                    return Err(Refusal::new(
                        "4011",
                        format!("cannot return {:?} as tri value", v.ty),
                    ));
                };
                (
                    flag.to_string(),
                    Self::dual_int_name(nm),
                    Self::dual_float_name(nm),
                )
            }
            _ => {
                return Err(Refusal::new(
                    "4011",
                    format!("cannot return {:?} as tri value", v.ty),
                ));
            }
        };
        Ok(format!(
            "{} {{ is_int: {}, i: {}, f: {} }}",
            out_name, flag, i, f
        ))
    }
}
