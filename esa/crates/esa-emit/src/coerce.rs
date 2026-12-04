//! G28: numeric/atom coercion — moved out of lib.rs so lib.rs stays
//! under the 700-line cap (the Translator method is unchanged).
use crate::Translator;
use esa_ast::{Refusal, Ty, Val, Value};

impl Translator {
    pub fn coerce(&self, val: &Val, to_type: &Ty) -> Result<Val, Refusal> {
        if val.ty == *to_type {
            return Ok(val.clone());
        }
        if val.ty == Ty::I64 && *to_type == Ty::F64 {
            let code = &val.code;
            if let crate::Code::Str(s) = code {
                let stripped = s.strip_prefix('-').unwrap_or(s.as_str());
                if !stripped.is_empty() && stripped.chars().all(|c| c.is_ascii_digit()) {
                    let n: i64 = s.parse().unwrap_or(0);
                    let static_f = match &val.statik {
                        Some(Value::Int(i)) => Some(Value::Float(*i as f64)),
                        Some(Value::Float(f)) => Some(Value::Float(*f)),
                        _ => None,
                    };
                    return Ok(Val::new(
                        crate::Code::Str(esa_ast::ty::float_lit(n as f64)),
                        Ty::F64,
                        static_f,
                    ));
                }
            }
            return Ok(Val::new(
                crate::Code::Str(format!("({} as f64)", val.code.as_str())),
                Ty::F64,
                None,
            ));
        }
        if val.ty == Ty::F64 && *to_type == Ty::I64 {
            return Ok(Val::new(
                crate::Code::Str(format!("({} as i64)", val.code.as_str())),
                Ty::I64,
                None,
            ));
        }
        if val.ty == Ty::Atom && *to_type == Ty::I64 {
            return Ok(Val::new(val.code.clone(), Ty::I64, val.statik.clone()));
        }
        if val.ty == Ty::I64 && *to_type == Ty::Atom {
            return Ok(Val::new(val.code.clone(), Ty::Atom, val.statik.clone()));
        }
        Err(Refusal::new(
            "4011",
            format!("cannot coerce {:?} to {:?}", val.ty, to_type),
        ))
    }

    /// Render list-literal elements, coercing each to the joined
    /// element type (G29: [1, 2.5] joins to F64; rendering the int
    /// element as "1" makes sa reject the array literal as mixed
    /// element tags). No-op when types already match.
    pub fn list_elem_codes(&self, elems: &[Val], et: &Ty) -> Result<Vec<String>, Refusal> {
        let mut parts: Vec<String> = Vec::new();
        for e in elems {
            let e = self.coerce(e, et)?;
            parts.push(crate::expr::elem_code(&e)?);
        }
        Ok(parts)
    }
}
