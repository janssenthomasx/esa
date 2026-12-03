//! Expression lowering (mirrors Python Translator.lower_expr and
//! _lower_list/_lower_binop/_lower_call/_lower_local_call/_build_struct
//! plus _bind_pattern/_bind_bin_pattern/_bind_bin_segments/_lower_bin/
//! _lower_comp/_lower_lists_sum/_lower_lists_foldl/_lower_send/_lower_try).
use crate::{ Translator, Writer };
use esa_ast::value::{ atom, type_of_value, Env };
use esa_ast::{ Code, Node, Refusal, Ty, Val, Value };
use esa_ast::ty::{ float_lit, join_types, py_repr_f64 };
use std::collections::HashMap;

/// Lowering environment: Erlang var name -> lowered value.
pub type VEnv = HashMap<String, Val>;

/// Python str() of an evaluator value (used for cons tails).
pub(crate) fn py_str_value(v: &Value) -> String {
    match v {
        Value::Int(n) => n.to_string(),
        Value::Float(f) => py_repr_f64(*f),
        Value::Atom(a) => format!("('atom', '{}')", a),
        Value::Tuple(items) => {
            let inner: Vec<String> = items.iter().map(py_str_value).collect();
            format!("('tuple', [{}])", inner.join(", "))
        }
        Value::List(items) => {
            let inner: Vec<String> = items.iter().map(py_str_value).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Bytes(bs) => {
            // Python repr(bytes): b'...' with printable chars literal,
            // backslash/quote escaped, other bytes as \xNN.
            let mut s = String::new();
            for b in bs {
                match b {
                    0x5c => s.push_str("\\\\"),
                    0x27 => s.push_str("\\'"),
                    0x0a => s.push_str("\\n"),
                    0x0d => s.push_str("\\r"),
                    0x09 => s.push_str("\\t"),
                    0x20..=0x7e => s.push(*b as char),
                    _ => s.push_str(&format!("\\x{:02x}", b)),
                }
            }
            format!("b'{}'", s)
        }
        Value::Fun(_, _, _) => "<fun>".to_string(),
    }
}


/// G19 (Item 6): render a list element's code as an inline array
/// element. A nested list, a string, or a static binary has a Pair
/// code (its array literal) — calling as_str() on it panicked the
/// emitter (e.g. ["a", "b"] and [[1, 2], [3, 4]] crashed with
/// "Val.code is not a plain string"). A byte-slice element has no
/// inline form and is refused loudly.
fn elem_code(e: &Val) -> Result<String, Refusal> {
    match &e.code {
        Code::Str(s) => Ok(s.clone()),
        Code::Pair(arr, _) => Ok(arr.clone()),
        Code::Slice(..) => Err(Refusal::new(
            "4012",
            "list element has no array form".to_string(),
        )),
    }
}

impl Translator {
    pub fn tmp(&mut self) -> String {
        self.tmp_n += 1;
        format!("t{}", self.tmp_n)
    }

    pub fn atom_code_global(&mut self, name: &str) -> i64 {
        if let Some((_, c)) = self.global_atoms.iter().find(|(n, _)| n == name) {
            return *c;
        }
        let c = self.global_atoms.len() as i64 + 1;
        self.global_atoms.push((name.to_string(), c));
        c
    }

    pub fn lower_expr(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
        want: Option<&Ty>,
    ) -> Result<Val, Refusal> {
        match node {
            Node::Acc => Ok(Val::new(Code::Str("acc".to_string()), Ty::Unknown, None)),
            Node::Int(n) => Ok(Val::new(
                Code::Str(n.to_string()),
                Ty::I64,
                Some(Value::Int(*n)),
            )),
            Node::Float(f) => Ok(Val::new(
                Code::Str(float_lit(*f)),
                Ty::F64,
                Some(Value::Float(*f)),
            )),
            Node::Atom(name) => {
                if name == "true" {
                    return Ok(Val::new(
                        Code::Str("true".to_string()),
                        Ty::Bool,
                        Some(atom("true")),
                    ));
                }
                if name == "false" {
                    return Ok(Val::new(
                        Code::Str("false".to_string()),
                        Ty::Bool,
                        Some(atom("false")),
                    ));
                }
                if let Some(table) = atoms {
                    if let Some((_, c)) = table.iter().find(|(n, _)| n == name) {
                        return Ok(Val::new(
                            Code::Str(c.to_string()),
                            Ty::Atom,
                            Some(atom(name)),
                        ));
                    }
                }
                // G11 Item 2/5: an atom value with no local code
                // table (e.g. an element of a list a function
                // returns, like sentence()'s words) takes the
                // GLOBAL atom code — the only numbering shared
                // across functions (the actor-message precedent).
                // Consumers compare it the same way: list-pattern
                // literal heads and `==` both read the global
                // code, so the value round-trips. A case pattern
                // on a plain atom still uses the enclosing
                // function's input table (known limitation, see
                // RESULT-gate11.md).
                let c = self.atom_code_global(name);
                Ok(Val::new(
                    Code::Str(c.to_string()),
                    Ty::Atom,
                    Some(atom(name)),
                ))
            }
            Node::Var(v) => env
                .get(v)
                .cloned()
                .ok_or_else(|| Refusal::new("4011", format!("unbound variable {}", v))),
            Node::Str(s) => {
                let vals: Vec<Value> = s.chars().map(|c| Value::Int(c as i64)).collect();
                let arr = format!(
                    "[{}]",
                    vals.iter()
                        .map(|v| match v {
                            Value::Int(n) => n.to_string(),
                            _ => unreachable!(),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                Ok(Val::new(
                    Code::Pair(arr, vals.len().to_string()),
                    Ty::List(Box::new(Ty::I64), vals.len()),
                    Some(Value::List(vals)),
                ))
            }
            Node::Tuple(_) => {
                // G14 (C3): a record construction tuple lowers to
                // its Rec_<name> struct literal (see records.rs).
                if self.record_tuple_def(node).is_some() {
                    return self.lower_record_tuple(node, env, w, atoms);
                }
                if let Some(Ty::Struct(name)) = want {
                    let name = name.clone();
                    return self.build_struct(node, env, w, &name);
                }
                Err(Refusal::new(
                    "4012",
                    "tuple literal without a target struct".to_string(),
                ))
            }
            Node::List { .. } => self.lower_list(node, env, w, atoms, want),
            Node::Bin { .. } => self.lower_bin(node, env, w),
            Node::BinOp { op, l, r } => {
                self.lower_binop(op, l, r, env, w, atoms)
            }
            Node::UnOp { op, e } => {
                let v = self.lower_expr(e, env, w, atoms, None)?;
                match op.as_str() {
                    "-" => {
                        let static_neg = match &v.statik {
                            Some(Value::Int(n)) => Some(Value::Int(-n)),
                            Some(Value::Float(f)) => Some(Value::Float(-f)),
                            _ => None,
                        };
                        if v.ty == Ty::F64 {
                            Ok(Val::new(
                                Code::Str(format!("(-{})", v.code.as_str())),
                                Ty::F64,
                                static_neg,
                            ))
                        } else {
                            Ok(Val::new(
                                Code::Str(format!("(-{})", v.code.as_str())),
                                Ty::I64,
                                static_neg,
                            ))
                        }
                    }
                    "not" => Ok(Val::new(
                        Code::Str(format!("(!{})", v.code.as_str())),
                        Ty::Bool,
                        None,
                    )),
                    _ => Err(Refusal::new("4012", "bad unary op".to_string())),
                }
            }
            Node::Call { .. } => self.lower_call(node, env, w, atoms),
            Node::Match { pat, expr } => {
                let v = self.lower_expr(expr, env, w, atoms, None)?;
                self.bind_pattern(pat, &v, env, w, atoms)?;
                Ok(v)
            }
            Node::Case { .. } => Err(Refusal::new(
                "4012",
                "case in expression position is only supported as a match right-hand side (G14)".to_string(),
            )),
            Node::Comp { .. } => self.lower_comp(node, env, w, atoms),
            Node::Begin { body } => {
                let mut v: Option<Val> = None;
                for e in body {
                    v = Some(self.lower_expr(e, env, w, atoms, None)?);
                }
                v.ok_or_else(|| Refusal::new("4012", "empty begin".to_string()))
            }
            Node::Fun { params, body } => {
                // G13 (C7): a fun value. Its body is lowered when
                // the fun is applied (see lower_call); here it is
                // only a static value. The captured env records the
                // static values visible at the definition site.
                let mut fenv = Env::new();
                for (k, v) in env.iter() {
                    if let Some(sv) = &v.statik {
                        fenv.insert(k.clone(), sv.clone());
                    }
                }
                Ok(Val::new(
                    Code::Str(String::new()),
                    Ty::Unknown,
                    Some(Value::Fun(params.clone(), body.clone(), fenv)),
                ))
            }
            Node::FunRef { name, arity } => {
                // G13 (C7): `fun name/arity` as a value resolves to
                // the named function's single clause (the same rule
                // as the higher-order resolve_fun_arg); a
                // multi-clause or unknown function is 4007.
                let key = (name.clone(), *arity as usize);
                let clauses = match self.module.get_func(&key) {
                    Some(c) => c.clone(),
                    None => {
                        return Err(Refusal::new(
                            "4007",
                            format!("fun reference to unknown function {}/{}", name, arity),
                        ))
                    }
                };
                if clauses.len() != 1 {
                    return Err(Refusal::new(
                        "4007",
                        "fun capture of multi-clause function not supported".to_string(),
                    ));
                }
                let mut fenv = Env::new();
                for (k, v) in env.iter() {
                    if let Some(sv) = &v.statik {
                        fenv.insert(k.clone(), sv.clone());
                    }
                }
                Ok(Val::new(
                    Code::Str(String::new()),
                    Ty::Unknown,
                    Some(Value::Fun(
                        clauses[0].args.clone(),
                        clauses[0].body.clone(),
                        fenv,
                    )),
                ))
            }
            Node::Send { .. } => self.lower_send(node, env, w, atoms),
            Node::Receive { .. } => Err(Refusal::new(
                "3002",
                "receive outside actor lowering".to_string(),
            )),
            Node::Try { .. } => self.lower_try(node, env, w, atoms),
            Node::BinStr(_) => Err(Refusal::new("4012", "cannot lower binstr".to_string())),
            Node::BinSeg { .. } => Err(Refusal::new("4012", "cannot lower binseg".to_string())),
        }
    }

    pub(crate) fn lower_list(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
        want: Option<&Ty>,
    ) -> Result<Val, Refusal> {
        let (items, tail) = match node {
            Node::List { items, tail } => (items, tail),
            _ => unreachable!(),
        };
        if let Some(tail_node) = tail {
            // G11 Item 3: a tail that is not statically evaluable is
            // built at runtime (allocate, write the heads, while-copy
            // the tail) instead of refusing 4012.
            let tv = match self.ev.ev(tail_node, &mut Env::new()) {
                Ok(tv) => tv,
                Err(_) => {
                    return self.lower_runtime_cons(items, tail_node, env, w, atoms, want);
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
            let tail_ty = match &tv {
                Value::List(items) if !items.is_empty() => type_of_value(&tv)?,
                _ => Ty::I64,
            };
            et = join_types(&et, &tail_ty)?;
            // G19 (Item 6): a head element with a Pair code (a
            // nested list, a string, a static binary) renders as
            // its array literal; as_str() on it panicked.
            let mut parts: Vec<String> = Vec::new();
            for h in &head {
                parts.push(elem_code(h)?);
            }
            let n = head.len()
                + match &tv {
                    Value::List(tv_items) => {
                        for x in tv_items {
                            parts.push(py_str_value(x));
                        }
                        tv_items.len()
                    }
                    _ => {
                        return Err(Refusal::new(
                            "4012",
                            "cons onto non-list".to_string(),
                        ))
                    }
                };
            // D2 (G8): pad a list literal passed to a list parameter
            // up to the wanted size (build-exe requires the array
            // argument to be exactly the declared size). The length
            // stays the true length; the padded slots are dead.
            if let Some(Ty::List(wet, wn)) = want {
                if *wn > n {
                    let zero = match **wet {
                        Ty::F64 => "0.0",
                        Ty::Bool => "false",
                        _ => "0",
                    };
                    for _ in n..*wn {
                        parts.push(zero.to_string());
                    }
                }
            }
            let arr = format!("[{}]", parts.join(", "));
            return Ok(Val::new(
                Code::Pair(arr, n.to_string()),
                Ty::List(Box::new(et), n),
                None,
            ));
        }
        let mut elems: Vec<Val> = Vec::new();
        for x in items {
            elems.push(self.lower_expr(x, env, w, atoms, None)?);
        }
        let mut et = Ty::Unknown;
        for e in &elems {
            et = join_types(&et, &e.ty)?;
        }
        if et == Ty::Unknown {
            et = Ty::I64;
            if let Some(Ty::List(wet, _)) = want {
                et = (**wet).clone();
            }
        }
        // G19 (Item 6): Pair-coded elements render as their array
        // literal (see elem_code); as_str() on them panicked.
        let mut parts: Vec<String> = Vec::new();
        for e in &elems {
            parts.push(elem_code(e)?);
        }
        let arr = format!("[{}]", parts.join(", "));
        // D2 (G8): pad a list literal passed to a list parameter up
        // to the wanted size (build-exe requires the array argument
        // to be exactly the declared size). The length string stays
        // the true length; the padded slots are dead.
        let arr = if let Some(Ty::List(wet, wn)) = want {
            if *wn > elems.len() {
                let zero = match **wet {
                    Ty::F64 => "0.0",
                    Ty::Bool => "false",
                    _ => "0",
                };
                let mut parts = parts.clone();
                for _ in elems.len()..*wn {
                    parts.push(zero.to_string());
                }
                format!("[{}]", parts.join(", "))
            } else {
                arr
            }
        } else {
            arr
        };
        let static_v = self.ev.ev(node, &mut Env::new()).ok();
        Ok(Val::new(
            Code::Pair(arr, elems.len().to_string()),
            Ty::List(Box::new(et), elems.len()),
            static_v,
        ))
    }
    pub(crate) fn lower_binop(
        &mut self,
        op: &str,
        l_node: &Node,
        r_node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        if matches!(op, "andalso" | "orelse" | "and" | "or") {
            let l = self.lower_expr(l_node, env, w, atoms, None)?;
            let r = self.lower_expr(r_node, env, w, atoms, None)?;
            let sop = if op == "andalso" || op == "and" { "&&" } else { "||" };
            return Ok(Val::new(
                Code::Str(format!(
                    "({} {} {})",
                    l.code.as_str(),
                    sop,
                    r.code.as_str()
                )),
                Ty::Bool,
                None,
            ));
        }
        if matches!(
            op,
            "==" | "/=" | "=:= " | "=:=" | "=/=" | "=<" | "<" | ">" | ">="
        ) {
            let mut l = self.lower_expr(l_node, env, w, atoms, None)?;
            let mut r = self.lower_expr(r_node, env, w, atoms, None)?;
            // G19 (Item 6): a binary literal lowers to a char-list
            // Pair (lower_bin's static path), but its value is a
            // Bytes — normalize a Bin operand node into a Bytes temp
            // (via bytes_from_static) so the Bytes checks below see
            // it. A variable bound to a static binary keeps the
            // char-list type; only dynamic binaries and literals take
            // the bytes_eq path.
            if matches!(l_node, Node::Bin { .. }) {
                if let Ok(Value::Bytes(bs)) = self.ev.ev(l_node, &mut Env::new()) {
                    let t = self.bytes_from_static(&Value::Bytes(bs.clone()), w)?;
                    l = Val::new(Code::Str(t), Ty::Bytes, Some(Value::Bytes(bs)));
                }
            }
            if matches!(r_node, Node::Bin { .. }) {
                if let Ok(Value::Bytes(bs)) = self.ev.ev(r_node, &mut Env::new()) {
                    let t = self.bytes_from_static(&Value::Bytes(bs.clone()), w)?;
                    r = Val::new(Code::Str(t), Ty::Bytes, Some(Value::Bytes(bs)));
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
                // equal. Only concrete other-side types fold;
                // ByteSlice (itself binary), Dual (two-form
                // representation) and Unknown stay refused below.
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
            if matches!(l.code, Code::Pair(..) | Code::Slice(..))
                || matches!(r.code, Code::Pair(..) | Code::Slice(..))
            {
                return Err(Refusal::new(
                    "4012",
                    "equality comparison on lists not supported".to_string(),
                ));
            }
            if matches!(lt, Ty::I64 | Ty::F64) && matches!(rt, Ty::I64 | Ty::F64) {
                let t = if lt == Ty::F64 || rt == Ty::F64 {
                    Ty::F64
                } else {
                    Ty::I64
                };
                l = self.coerce(&l, &t)?;
                r = self.coerce(&r, &t)?;
            } else if lt == Ty::Atom || rt == Ty::Atom {
                l = self.coerce(&l, &Ty::I64)?;
                r = self.coerce(&r, &Ty::I64)?;
            }
            let m = match op {
                "==" => "==",
                "/=" => "!=",
                "=:=" | "=:= " => "==",
                "=/=" => "!=",
                "=<" => "<=",
                "<" => "<",
                ">" => ">",
                ">=" => ">=",
                _ => unreachable!(),
            };
            return Ok(Val::new(
                Code::Str(format!(
                    "({} {} {})",
                    l.code.as_str(),
                    m,
                    r.code.as_str()
                )),
                Ty::Bool,
                None,
            ));
        }
        if op == "++" {
            let l = self.lower_expr(l_node, env, w, atoms, None)?;
            let r = self.lower_expr(r_node, env, w, atoms, None)?;
            if let (Some(ls), Some(rs)) = (&l.statik, &r.statik) {
                if let (Value::List(lv), Value::List(rv)) = (ls, rs) {
                    let mut vals = lv.clone();
                    vals.extend(rv.iter().cloned());
                    let et = match &l.ty {
                        Ty::List(e, _) => (**e).clone(),
                        _ => Ty::I64,
                    };
                    let arr = format!(
                        "[{}]",
                        vals.iter().map(py_str_value).collect::<Vec<_>>().join(", ")
                    );
                    return Ok(Val::new(
                        Code::Pair(arr, vals.len().to_string()),
                        Ty::List(Box::new(et), vals.len()),
                        Some(Value::List(vals)),
                    ));
                }
            }
            return Err(Refusal::new("4012", "++ on non-static lists".to_string()));
        }
        if op == "--" {
            return Err(Refusal::new(
                "4012",
                "-- not supported in this subset".to_string(),
            ));
        }
        if matches!(op, "+" | "-" | "*" | "/" | "div" | "rem") {
            let mut l = self.lower_expr(l_node, env, w, atoms, None)?;
            let mut r = self.lower_expr(r_node, env, w, atoms, None)?;
            if op == "/" {
                l = self.coerce(&l, &Ty::F64)?;
                r = self.coerce(&r, &Ty::F64)?;
                return Ok(Val::new(
                    Code::Str(format!("({} / {})", l.code.as_str(), r.code.as_str())),
                    Ty::F64,
                    None,
                ));
            }
            if op == "div" {
                l = self.coerce(&l, &Ty::I64)?;
                r = self.coerce(&r, &Ty::I64)?;
                return Ok(Val::new(
                    Code::Str(format!("({} / {})", l.code.as_str(), r.code.as_str())),
                    Ty::I64,
                    None,
                ));
            }
            if op == "rem" {
                l = self.coerce(&l, &Ty::I64)?;
                r = self.coerce(&r, &Ty::I64)?;
                return Ok(Val::new(
                    Code::Str(format!("({} % {})", l.code.as_str(), r.code.as_str())),
                    Ty::I64,
                    None,
                ));
            }
            let t = if l.ty == Ty::F64 || r.ty == Ty::F64 {
                Ty::F64
            } else {
                Ty::I64
            };
            l = self.coerce(&l, &t)?;
            r = self.coerce(&r, &t)?;
            return Ok(Val::new(
                Code::Str(format!(
                    "({} {} {})",
                    l.code.as_str(),
                    op,
                    r.code.as_str()
                )),
                t,
                None,
            ));
        }
        Err(Refusal::new("4012", format!("bad binary op {}", op)))
    }

}
