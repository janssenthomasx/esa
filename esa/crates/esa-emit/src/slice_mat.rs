//! G23: ByteSlice comparisons — materialize a byte slice (a view into
//! a string's char array, bound by a binary pattern) into a Bytes
//! temp, so slice comparisons go through bytes_cmp / bytes_eq, and
//! fold slice-vs-non-binary comparisons by Erlang term order.
//!
//! A ByteSlice value is `Code::Slice(arr, off, ln)` with
//! `Ty::ByteSlice(pos, len_opt)` (bind.rs, List branch). The parent
//! `arr` is the string's Pair array; the slice is its bytes
//! `arr[off .. off+len]`. There is no Bytes-ification in sla_std for
//! a sub-range of a char array, so the materialization is emitted
//! here: bytes_new + bytes_push per byte, unrolled when the length is
//! statically known, a while loop otherwise (the loop form is
//! verified by /tmp/t_loop_g23.sla: `[PASS] slice loop materialize`;
//! note a while block takes no trailing `;`, unlike an if block).
use crate::{is_simple_path, Translator, Writer};
use esa_ast::{Code, Refusal, Ty, Val};

impl Translator {
    /// Materialize a ByteSlice Val into a fresh Bytes temp holding the
    /// slice's bytes. Returns the temp name.
    pub fn materialize_byteslice(&mut self, v: &Val, w: &mut Writer) -> Result<String, Refusal> {
        let (arr, off, ln) = match &v.code {
            Code::Slice(a, o, l) => (a.clone(), o.clone(), l.clone()),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "byte slice value without slice code".to_string(),
                ))
            }
        };
        // The parent array is re-read once per pushed byte; bind it
        // to a temp first unless it is already a plain path.
        let arr = if is_simple_path(&arr) {
            arr
        } else {
            let t = self.tmp();
            w.w(&format!("let {} = {};", t, arr));
            t
        };
        let mut cur = self.tmp();
        w.w(&format!("let {} = bytes_new();", cur));
        match &v.ty {
            Ty::ByteSlice(_, Some(n)) => {
                for i in 0..*n {
                    let nb = self.tmp();
                    w.w(&format!(
                        "let {} = bytes_push(&{}, ({}[{} + {}] as u8));",
                        nb, cur, arr, off, i
                    ));
                    cur = nb;
                }
            }
            Ty::ByteSlice(_, None) => {
                let idx = self.tmp();
                w.w(&format!("let {} = {};", idx, off));
                w.open(&format!("while {} < {} + {}", idx, off, ln));
                w.w(&format!(
                    "{} = bytes_push(&{}, ({}[{}] as u8));",
                    cur, cur, arr, idx
                ));
                w.w(&format!("{} = {} + 1;", idx, idx));
                w.close_nosemi();
            }
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "byte slice value without slice type".to_string(),
                ))
            }
        }
        Ok(cur)
    }

    /// Lower a comparison in which at least one side is Bytes or a
    /// ByteSlice. The Bytes logic is unchanged from G21 (moved here
    /// from expr.rs in G23 so expr.rs stays under the 700-line cap).
    pub fn lower_binary_comparison(
        &mut self,
        op: &str,
        l: Val,
        r: Val,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let mut l = l;
        let mut r = r;
        // G23 (Items 1-2): a ByteSlice operand is a bitstring. Against
        // a Bytes or another ByteSlice it needs content comparison:
        // materialize it into a Bytes temp first. Against a concrete
        // non-binary type it folds by Erlang term order without
        // materializing: only the type is rewritten to Bytes and the
        // mixed fold below returns a constant (the operand code is
        // already lowered, so no side effect is lost). Unknown stays
        // refused (G24: Dual folds — a Dual value is never a
        // bitstring).
        let lt = l.ty.clone();
        let rt = r.ty.clone();
        if matches!(lt, Ty::ByteSlice(..)) || matches!(rt, Ty::ByteSlice(..)) {
            let other = if matches!(lt, Ty::ByteSlice(..)) {
                rt.clone()
            } else {
                lt.clone()
            };
            if matches!(other, Ty::Bytes | Ty::ByteSlice(..)) {
                if matches!(lt, Ty::ByteSlice(..)) {
                    let t = self.materialize_byteslice(&l, w)?;
                    l = Val::new(Code::Str(t), Ty::Bytes, None);
                }
                if matches!(rt, Ty::ByteSlice(..)) {
                    let t = self.materialize_byteslice(&r, w)?;
                    r = Val::new(Code::Str(t), Ty::Bytes, None);
                }
            } else if matches!(
                other,
                Ty::I64
                    | Ty::F64
                    | Ty::Bool
                    | Ty::Atom
                    | Ty::List(..)
                    | Ty::TupleVal(..)
                    | Ty::Struct(..)
                    | Ty::Res
                    | Ty::Dual
            ) {
                if matches!(lt, Ty::ByteSlice(..)) {
                    l.ty = Ty::Bytes;
                }
                if matches!(rt, Ty::ByteSlice(..)) {
                    r.ty = Ty::Bytes;
                }
            } else {
                return Err(Refusal::new(
                    "4012",
                    "comparison between binary and non-binary not supported".to_string(),
                ));
            }
        }
        let lt = l.ty.clone();
        let rt = r.ty.clone();
        // G19 (Item 6): Bytes equality goes through bytes_eq (a
        // Bytes value has no == form in .sla; calling as_str()
        // on a Bytes operand panicked the emitter, e.g.
        // <<"a">> == <<"a">> crashed). A list operand (Pair/Slice
        // code) likewise has no scalar == form and is refused
        // loudly instead of panicking (e.g. "a" == "b" crashed
        // the same way).
        // G21 (Items 1-2): Bytes ordering goes through bytes_cmp,
        // and a mixed binary/non-binary comparison folds by
        // Erlang term order (bitstring is maximal).
        if lt == Ty::Bytes || rt == Ty::Bytes {
            if lt == Ty::Bytes && rt == Ty::Bytes {
                let ls = self.materialize(l.code.as_str(), w);
                let rs = self.materialize(r.code.as_str(), w);
                if ls == rs {
                    // Same temp: == / =:= / =< / >= are
                    // true, /= / < / > are false.
                    let c = matches!(
                        op,
                        "==" | "=:=" | "=:= " | "=<" | ">="
                    );
                    return Ok(Val::new(
                        Code::Str(c.to_string()),
                        Ty::Bool,
                        None,
                    ));
                }
                if matches!(op, "==" | "/=" | "=:=" | "=:= " | "=/=") {
                    let eq = format!("bytes_eq(&{}, &{})", ls, rs);
                    let code = if matches!(op, "/=" | "=/=") {
                        format!("(!{})", eq)
                    } else {
                        format!("({})", eq)
                    };
                    return Ok(Val::new(Code::Str(code), Ty::Bool, None));
                }
                // Bytes ordering: bytes_cmp is byte-wise
                // lexicographic with the shorter prefix first
                // (sla_std/bytes.sla §204) — the Erlang
                // binary order.
                let cmp = format!("bytes_cmp(&{}, &{})", ls, rs);
                let rop = match op {
                    "<" => "<",
                    "=<" => "<=",
                    ">" => ">",
                    ">=" => ">=",
                    _ => unreachable!(),
                };
                return Ok(Val::new(
                    Code::Str(format!("({} {} 0)", cmp, rop)),
                    Ty::Bool,
                    None,
                ));
            }
            // Exactly one side is a binary: fold by Erlang term
            // order. Bitstring outranks every other type, so a
            // non-binary value is always smaller and never
            // equal. Only concrete other-side types fold; Unknown
            // stays refused below (G24: Dual folds — a Dual value
            // is never a bitstring).
            let (b_left, other) = if lt == Ty::Bytes {
                (true, rt.clone())
            } else {
                (false, lt.clone())
            };
            if matches!(
                other,
                Ty::I64
                    | Ty::F64
                    | Ty::Bool
                    | Ty::Atom
                    | Ty::List(..)
                    | Ty::TupleVal(..)
                    | Ty::Struct(..)
                    | Ty::Res
                    | Ty::Dual
            ) {
                let c = match op {
                    "==" | "=:=" | "=:= " => false,
                    "/=" | "=/=" => true,
                    "<" | "=<" => !b_left,
                    ">" | ">=" => b_left,
                    _ => unreachable!(),
                };
                return Ok(Val::new(
                    Code::Str(c.to_string()),
                    Ty::Bool,
                    None,
                ));
            }
            return Err(Refusal::new(
                "4012",
                "comparison between binary and non-binary not supported".to_string(),
            ));
        }
        Err(Refusal::new(
            "4012",
            "comparison between binary and non-binary not supported".to_string(),
        ))
    }

    /// G25: comparison on a Dual return triple (a call result typed
    /// Struct(<Fn>Out) with the triple fields {is_float, i, f}).
    /// Only == / /= / =:= / =/= are supported. A Dual equals a
    /// number exactly when it is the float form and its f slot
    /// matches (== coerces int/float by value; =:= is exact, so a
    /// float form never equals an int); it equals an atom exactly
    /// when it is the atom form and its i slot is the atom's code;
    /// two Duals are equal exactly when their flags and slots all
    /// match. Against any other type (list, binary, tuple, struct)
    /// a Dual is never equal (Erlang term order). A Bool other side
    /// refuses 4012 (its code is a bool literal, not an atom code).
    /// Ordering (<, >, =<, >=) on a Dual return refuses 4012 (term
    /// order across the two forms needs a runtime branch the
    /// comparison does not emit yet).
    pub fn lower_dual_struct_comparison(
        &mut self,
        op: &str,
        l: Val,
        r: Val,
        _w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let trimmed = op.trim();
        if !matches!(trimmed, "==" | "/=" | "=:=" | "=/=") {
            return Err(Refusal::new(
                "4012",
                "ordering comparison on dual return value not supported".to_string(),
            ));
        }
        let exact = matches!(trimmed, "=:=" | "=/=");
        let negated = matches!(trimmed, "/=" | "=/=");
        let is_dual = |v: &Val| {
            matches!(&v.ty, Ty::Struct(s) if self.dual_out_structs.iter().any(|n| n == s))
        };
        if is_dual(&l) && is_dual(&r) {
            let eq = format!(
                "({}.is_float == {}.is_float && {}.i == {}.i && {}.f == {}.f)",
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
        let (d, other) = if is_dual(&l) {
            (l, r)
        } else {
            (r, l)
        };
        let dc = d.code.as_str();
        let eq = match &other.ty {
            Ty::F64 => {
                format!("({}.is_float && {}.f == {})", dc, dc, other.code.as_str())
            }
            Ty::I64 => {
                if exact {
                    "false".to_string()
                } else {
                    format!(
                        "({}.is_float && {}.f == ({} as f64))",
                        dc,
                        dc,
                        other.code.as_str()
                    )
                }
            }
            Ty::Atom => {
                format!("(!{}.is_float && {}.i == {})", dc, dc, other.code.as_str())
            }
            Ty::Bool => {
                return Err(Refusal::new(
                    "4012",
                    "comparison between dual return value and boolean not supported"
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
