//! Type descriptors (mirrors Python type tuples) and helpers:
//! sla_type, join_types, float_lit, Python-compatible float repr.
use crate::diag::Refusal;

/// A type descriptor. Mirrors Python: 'i64'/'f64'/'bool'/'atom' strings,
/// ('list', elem, size), ('bytes',), ('struct', name), ('res',),
/// ('tupleval', [...]), ('dual',), ('byteslice', None, off, len),
/// plus None (unknown) as Unknown.
#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    I64,
    F64,
    Bool,
    Atom,
    List(Box<Ty>, usize),
    Bytes,
    Struct(String),
    Res,
    TupleVal(Vec<Ty>),
    Dual,
    ByteSlice(usize, Option<usize>),
    Unknown,
}

/// Python repr(float): shortest round-trip, exponent with sign and at
/// least two digits (1e+16, 1.5e-07), 'inf'/'-inf'/'nan'.
pub fn py_repr_f64(v: f64) -> String {
    if v.is_nan() {
        return "nan".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let s = format!("{:?}", v);
    if let Some(pos) = s.find('e') {
        let (mant, exp) = s.split_at(pos);
        let exp_val: i32 = exp[1..].parse().unwrap_or(0);
        return format!("{}e{:+03}", mant, exp_val);
    }
    s
}

/// float_lit: repr(float(n)), appending ".0" when there is neither '.'
/// nor 'e' (mirrors Python float_lit).
pub fn float_lit(n: f64) -> String {
    let s = py_repr_f64(n);
    if s.contains('.') || s.contains('e') {
        s
    } else {
        format!("{}.0", s)
    }
}

pub fn sla_type(t: &Ty) -> Result<String, Refusal> {
    match t {
        Ty::I64 => Ok("i64".to_string()),
        Ty::F64 => Ok("f64".to_string()),
        Ty::Bool => Ok("bool".to_string()),
        Ty::Atom => Ok("i64".to_string()),
        Ty::List(et, n) => Ok(format!("[{}; {}]", sla_type(et)?, n)),
        Ty::Bytes => Ok("Bytes".to_string()),
        Ty::Struct(name) => Ok(name.clone()),
        Ty::Res => Ok("Res".to_string()),
        _ => Err(Refusal::new("4012", format!("cannot render type {:?}", t))),
    }
}

/// join_types mirrors Python join_types (None is Unknown here).
pub fn join_types(a: &Ty, b: &Ty) -> Result<Ty, Refusal> {
    if *a == Ty::Unknown {
        return Ok(b.clone());
    }
    if *b == Ty::Unknown {
        return Ok(a.clone());
    }
    if a == b {
        return Ok(a.clone());
    }
    if matches!((a, b), (Ty::I64, Ty::F64) | (Ty::F64, Ty::I64)) {
        return Ok(Ty::F64);
    }
    if let (Ty::List(ea, na), Ty::List(eb, nb)) = (a, b) {
        let et = join_types(ea, eb)?;
        let n = if *na != 0 && *nb != 0 {
            (*na).max(*nb)
        } else if *na != 0 {
            *na
        } else {
            *nb
        };
        return Ok(Ty::List(Box::new(et), n));
    }
    Err(Refusal::new(
        "4011",
        format!("type conflict {:?} vs {:?}", a, b),
    ))
}
