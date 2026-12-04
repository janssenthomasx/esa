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
use crate::{is_simple_path, node_children, Translator, Writer};
use esa_ast::{Code, Node, Refusal, Ty, Val, Value};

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
    /// == / /= / =:= / =/= compare by the fields: a Dual equals a
    /// number exactly when it is the float form and its f slot
    /// matches (== coerces int/float by value; =:= is exact, so a
    /// float form never equals an int); it equals an atom exactly
    /// when it is the atom form and its i slot is the atom's code;
    /// two Duals are equal exactly when their flags and slots all
    /// match. Against any other type (list, binary, tuple, struct)
    /// a Dual is never equal (Erlang term order). A Bool other side
    /// refuses 4012 (its code is a bool literal, not an atom code).
    /// G27 (A): ordering (<, >, =<, >=) is supported too, by
    /// Erlang term order (number < atom) — see
    /// lower_dual_struct_ordering. A pure-trace Ty::Dual operand
    /// still refuses 4012 in expr.rs.
    pub fn lower_dual_struct_comparison(
        &mut self,
        op: &str,
        l: Val,
        r: Val,
        _w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let trimmed = op.trim();
        if matches!(trimmed, "<" | ">" | "=<" | ">=") {
            return self.lower_dual_struct_ordering(trimmed, l, r);
        }
        if !matches!(trimmed, "==" | "/=" | "=:=" | "=/=") {
            return Err(Refusal::new(
                "4012",
                "comparison on dual return value not supported".to_string(),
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

    /// G27 (A): ordering (<, >, =<, >=) on a Dual return triple,
    /// by Erlang term order (number < atom). A Dual is float-form
    /// or atom-form: against a number it compares by its f slot
    /// when float (an atom form is greater than any number);
    /// against an atom it compares by the ALPHABETICAL rank of its
    /// atom — atom codes are assigned in first-encounter order, so
    /// raw code order does not match Erlang atom order; the
    /// comparison is expanded over the module's atoms (see
    /// module_atoms) instead of comparing codes. Two Duals combine
    /// the three term-order cases (float-float by f, float-atom by
    /// form, atom-atom by rank pairs). The operator is normalized
    /// so the Dual is always on the left (a Dual on the right flips
    /// < with > and =< with >=). Only number/atom/Dual other sides
    /// are handled; a Bool or any other type refuses 4012, as the
    /// equality arm does. The rank expansion refuses 4012 when
    /// some module atom has no code assigned yet (the expansion
    /// would silently miss it), when the atom side is not a literal
    /// (its name is unknown), or when a Dual-vs-Dual ordering
    /// would need more than 8 atoms (pair expansion cap).
    fn lower_dual_struct_ordering(
        &mut self,
        op: &str,
        l: Val,
        r: Val,
    ) -> Result<Val, Refusal> {
        let is_dual = |v: &Val| {
            matches!(&v.ty, Ty::Struct(s) if self.dual_out_structs.iter().any(|n| n == s))
        };
        let (d, other, flipped) = if is_dual(&l) {
            (l, r, false)
        } else if is_dual(&r) {
            (r, l, true)
        } else {
            return Err(Refusal::new(
                "4012",
                "ordering comparison on dual return value not supported".to_string(),
            ));
        };
        let op = if flipped {
            match op {
                "<" => ">",
                ">" => "<",
                "=<" => ">=",
                ">=" => "=<",
                _ => unreachable!(),
            }
        } else {
            op
        };
        let dc = d.code.as_str();
        let oc = other.code.as_str();
        // SLA spells the operator <= (Erlang =<); the Erlang `op`
        // is kept for the formula selection below.
        let sop = match op {
            "=<" => "<=",
            _ => op,
        };
        let ord = match &other.ty {
            Ty::F64 => match op {
                "<" | "=<" => format!("({}.is_float && {}.f {} {})", dc, dc, sop, oc),
                _ => format!("(!{}.is_float || {}.f {} {})", dc, dc, sop, oc),
            },
            Ty::I64 => match op {
                "<" | "=<" => {
                    format!("({}.is_float && {}.f {} ({} as f64))", dc, dc, sop, oc)
                }
                _ => {
                    format!("(!{}.is_float || {}.f {} ({} as f64))", dc, dc, sop, oc)
                }
            },
            Ty::Atom => {
                // Rank table: only an atom-involving ordering
                // needs it (a number comparison never touches
                // atoms, so it must not wait for atoms that only
                // appear later in the module).
                let ranks = self.atom_ranks()?;
                let rank_of = |name: &str| -> Option<usize> {
                    ranks.iter().find(|(n, _, _)| n == name).map(|(_, _, r)| *r)
                };
                let aname = match &other.statik {
                    Some(Value::Atom(n)) => n.clone(),
                    _ => {
                        return Err(Refusal::new(
                            "4012",
                            "ordering comparison on dual return value needs a literal atom"
                                .to_string(),
                        ));
                    }
                };
                let arank = match rank_of(&aname) {
                    Some(r) => r,
                    None => {
                        return Err(Refusal::new(
                            "4012",
                            "ordering comparison on dual return value needs all module atoms assigned"
                                .to_string(),
                        ));
                    }
                };
                let acode = ranks
                    .iter()
                    .find(|(n, _, _)| n == &aname)
                    .map(|(_, c, _)| *c)
                    .unwrap();
                let below: Vec<i64> = ranks
                    .iter()
                    .filter(|(_, _, r)| *r < arank)
                    .map(|(_, c, _)| *c)
                    .collect();
                let above: Vec<i64> = ranks
                    .iter()
                    .filter(|(_, _, r)| *r > arank)
                    .map(|(_, c, _)| *c)
                    .collect();
                match op {
                    "<" => Self::dual_atom_cmp(dc, &below, acode, true, false),
                    "=<" => Self::dual_atom_cmp(dc, &below, acode, true, true),
                    ">" => Self::dual_atom_cmp(dc, &above, acode, false, false),
                    ">=" => Self::dual_atom_cmp(dc, &above, acode, false, true),
                    _ => unreachable!(),
                }
            }
            Ty::Struct(_) if is_dual(&other) => {
                let ec = other.code.as_str();
                let ranks = self.atom_ranks()?;
                if ranks.len() > 8 {
                    return Err(Refusal::new(
                        "4012",
                        "ordering comparison between dual return values needs at most 8 module atoms"
                            .to_string(),
                    ));
                }
                let mut lt_pairs: Vec<String> = Vec::new();
                let mut gt_pairs: Vec<String> = Vec::new();
                for (_, gc, gr) in &ranks {
                    for (_, hc, hr) in &ranks {
                        if gr < hr {
                            lt_pairs.push(format!(
                                "(({}.i == {}) && ({}.i == {}))",
                                dc, gc, ec, hc
                            ));
                        }
                        if gr > hr {
                            gt_pairs.push(format!(
                                "(({}.i == {}) && ({}.i == {}))",
                                dc, gc, ec, hc
                            ));
                        }
                    }
                }
                let lt = if lt_pairs.is_empty() {
                    "false".to_string()
                } else {
                    format!("({})", lt_pairs.join(" || "))
                };
                let gt = if gt_pairs.is_empty() {
                    "false".to_string()
                } else {
                    format!("({})", gt_pairs.join(" || "))
                };
                let atom_arm = match op {
                    "<" => lt,
                    "=<" => format!("((({}.i == {}.i)) || {})", dc, ec, lt),
                    ">" => gt,
                    ">=" => format!("((({}.i == {}.i)) || {})", dc, ec, gt),
                    _ => unreachable!(),
                };
                match op {
                    "<" => format!(
                        "(({}.is_float && {}.is_float && {}.f < {}.f) || ({}.is_float && !{}.is_float) || (!{}.is_float && !{}.is_float && {}))",
                        dc, ec, dc, ec, dc, ec, dc, ec, atom_arm
                    ),
                    "=<" => format!(
                        "(({}.is_float && {}.is_float && {}.f <= {}.f) || ({}.is_float && !{}.is_float) || (!{}.is_float && !{}.is_float && {}))",
                        dc, ec, dc, ec, dc, ec, dc, ec, atom_arm
                    ),
                    ">" => format!(
                        "(({}.is_float && {}.is_float && {}.f > {}.f) || (!{}.is_float && {}.is_float) || (!{}.is_float && !{}.is_float && {}))",
                        dc, ec, dc, ec, dc, ec, dc, ec, atom_arm
                    ),
                    ">=" => format!(
                        "(({}.is_float && {}.is_float && {}.f >= {}.f) || (!{}.is_float && {}.is_float) || (!{}.is_float && !{}.is_float && {}))",
                        dc, ec, dc, ec, dc, ec, dc, ec, atom_arm
                    ),
                    _ => unreachable!(),
                }
            }
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "ordering comparison on dual return value not supported".to_string(),
                ));
            }
        };
        Ok(Val::new(Code::Str(format!("({})", ord)), Ty::Bool, None))
    }

    /// G27 (A): the Dual-vs-atom ordering formula. `codes` are the
    /// atom codes on the matching side of `a` (alphabetically below
    /// for </=<, above for >/>=); `float_first` selects the
    /// float-form arm (a float form is less than any atom);
    /// `with_eq` adds the `d.i == acode` equality for =</>=.
    fn dual_atom_cmp(dc: &str, codes: &[i64], acode: i64, float_first: bool, with_eq: bool) -> String {
        let mut terms: Vec<String> = Vec::new();
        if with_eq {
            terms.push(format!("({}.i == {})", dc, acode));
        }
        for c in codes {
            terms.push(format!("({}.i == {})", dc, c));
        }
        let disj = terms.join(" || ");
        if float_first {
            if disj.is_empty() {
                format!("({}.is_float)", dc)
            } else {
                format!("({}.is_float || {})", dc, disj)
            }
        } else if disj.is_empty() {
            "false".to_string()
        } else {
            format!("(!{}.is_float && ({}))", dc, disj)
        }
    }

    /// G27 (A): the rank table for an atom-involving Dual
    /// ordering: alphabetical order of all module atoms with each
    /// atom's assigned code. Refuses 4012 if any module atom has
    /// no code assigned yet — the expansion over this table would
    /// silently miss it. Only called from the Atom / Dual-vs-Dual
    /// arms, so a number comparison never waits on atoms that
    /// appear later in the module.
    fn atom_ranks(&self) -> Result<Vec<(String, i64, usize)>, Refusal> {
        let atoms = self.module_atoms();
        let mut ranks: Vec<(String, i64, usize)> = Vec::new();
        for (rank, name) in atoms.iter().enumerate() {
            match self
                .global_atoms
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, c)| *c)
            {
                Some(c) => ranks.push((name.clone(), c, rank)),
                None => {
                    return Err(Refusal::new(
                        "4012",
                        "ordering comparison on dual return value needs all module atoms assigned"
                            .to_string(),
                    ));
                }
            }
        }
        Ok(ranks)
    }

    /// G27 (A): all atom literals in the module (excluding
    /// true/false, which lower as Bool), sorted alphabetically.
    /// Atom codes are assigned in first-encounter order, so code
    /// order does not match Erlang atom order — ordering
    /// comparisons use the alphabetical rank from this set
    /// instead of raw codes. The set is complete: every atom value
    /// a program can produce is a literal in the module AST, so a
    /// rank expansion over this set covers every atom that can
    /// flow into a Dual.
    fn module_atoms(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (_, clauses) in &self.module.funcs {
            for cl in clauses {
                for n in &cl.args {
                    Self::collect_atoms(n, &mut out);
                }
                if let Some(g) = &cl.guard {
                    for n in g {
                        Self::collect_atoms(n, &mut out);
                    }
                }
                for n in &cl.body {
                    Self::collect_atoms(n, &mut out);
                }
            }
        }
        out.sort();
        out
    }

    /// Collect atom literal names under `node` (via
    /// node_children), excluding true/false.
    fn collect_atoms(node: &Node, out: &mut Vec<String>) {
        if let Node::Atom(name) = node {
            if name != "true" && name != "false" && !out.contains(name) {
                out.push(name.clone());
            }
        }
        for child in node_children(node) {
            Self::collect_atoms(&child, out);
        }
    }


    /// G27 (B): whether a value is a Dual return triple (a call
    /// result typed Struct(<Fn>Out)).
    pub(crate) fn is_dual_out(&self, v: &Val) -> bool {
        matches!(&v.ty, Ty::Struct(s) if self.dual_out_structs.iter().any(|n| n == s))
    }

    /// G27 (B): if `v` is a Dual return triple, emit the
    /// statement-level float-form guard (`if !t.is_float {
    /// panic(p); };`, panic code by the usual self.panic()
    /// convention) and replace it with its .f slot (F64). A
    /// non-Dual value is left untouched.
    pub(crate) fn dual_arith_operand(&mut self, v: &mut Val, w: &mut Writer) {
        if !self.is_dual_out(v) {
            return;
        }
        let dc = v.code.as_str().to_string();
        let p = self.panic();
        w.w(&format!("if !{}.is_float {{ panic({}); }};", dc, p));
        *v = Val::new(Code::Str(format!("({}.f)", dc)), Ty::F64, None);
    }

}
