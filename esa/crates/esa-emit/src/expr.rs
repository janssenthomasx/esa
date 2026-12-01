//! Expression lowering (mirrors Python Translator.lower_expr and
//! _lower_list/_lower_binop/_lower_call/_lower_local_call/_build_struct
//! plus _bind_pattern/_bind_bin_pattern/_bind_bin_segments/_lower_bin/
//! _lower_comp/_lower_lists_sum/_lower_lists_foldl/_lower_send/_lower_try).
use crate::{ Translator, Writer };
use esa_ast::value::{ atom, type_of_value, Env };
use esa_ast::{ Code, FnKey, Node, Refusal, Ty, Val, Value };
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
                "case in expression position: use lower_case_value".to_string(),
            )),
            Node::Comp { .. } => self.lower_comp(node, env, w, atoms),
            Node::Begin { body } => {
                let mut v: Option<Val> = None;
                for e in body {
                    v = Some(self.lower_expr(e, env, w, atoms, None)?);
                }
                v.ok_or_else(|| Refusal::new("4012", "empty begin".to_string()))
            }
            Node::Fun { .. } => Err(Refusal::new(
                "4007",
                "anonymous fun outside spawn/foldl".to_string(),
            )),
            Node::FunRef { .. } => Err(Refusal::new(
                "4007",
                "fun reference not supported".to_string(),
            )),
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
            let mut parts: Vec<String> =
                head.iter().map(|h| h.code.as_str().to_string()).collect();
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
        let arr = format!(
            "[{}]",
            elems
                .iter()
                .map(|e| e.code.as_str().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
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
                let mut parts: Vec<String> = elems
                    .iter()
                    .map(|e| e.code.as_str().to_string())
                    .collect();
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
            let lt = l.ty.clone();
            let rt = r.ty.clone();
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

    pub(crate) fn lower_call(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let (module, name, args) = match node {
            Node::Call { module, name, args } => (module, name, args),
            _ => unreachable!(),
        };
        if module.as_deref() == Some("io") && name == "format" {
            return Err(Refusal::new(
                "4012",
                "io:format handled by print lowering".to_string(),
            ));
        }
        if module.as_deref() == Some("lists") && name == "sum" {
            return self.lower_lists_sum(node, env, w, atoms);
        }
        if module.as_deref() == Some("lists") && name == "foldl" {
            return self.lower_lists_foldl(node, env, w, atoms);
        }
        if module.as_deref() == Some("lists") && name == "map" {
            return self.lower_lists_map(node, env, w, atoms);
        }
        if module.as_deref() == Some("lists") && name == "filter" {
            return self.lower_lists_filter(node, env, w, atoms);
        }
        if module.is_some() {
            return Err(Refusal::new(
                "4010",
                format!(
                    "unsupported remote call {}:{}/{}",
                    module.as_ref().unwrap(),
                    name,
                    args.len()
                ),
            ));
        }
        if name == "length" {
            let v = self.lower_expr(&args[0], env, w, atoms, None)?;
            if matches!(v.ty, Ty::List(_, _)) {
                let ln = match &v.code {
                    Code::Pair(_, ln) => ln.clone(),
                    _ => unreachable!(),
                };
                // G11 Item 5: the static value is only the true
                // length when the length code is a plain integer
                // literal; a runtime length (e.g. "t.n", "acc_len")
                // must not claim a static value (the type size is
                // the array size, not the runtime length).
                let static_v = ln.parse::<i64>().ok().map(Value::Int);
                return Ok(Val::new(
                    Code::Str(ln),
                    Ty::I64,
                    static_v,
                ));
            }
            return Err(Refusal::new("4012", "length/1 on non-list".to_string()));
        }
        if name == "byte_size" {
            let v = self.lower_expr(&args[0], env, w, atoms, None)?;
            if v.ty == Ty::Bytes {
                return Ok(Val::new(
                    Code::Str(format!("bytes_len(&{})", v.code.as_str())),
                    Ty::I64,
                    None,
                ));
            }
            if let Ty::ByteSlice(_, _) = v.ty {
                let ln = match &v.code {
                    Code::Slice(_, _, ln) => ln.clone(),
                    _ => unreachable!(),
                };
                return Ok(Val::new(Code::Str(ln), Ty::I64, None));
            }
            return Err(Refusal::new(
                "4012",
                "byte_size/1 on non-binary".to_string(),
            ));
        }
        if name == "binary_to_list" {
            let v = self.lower_expr(&args[0], env, w, atoms, None)?;
            if let Ty::ByteSlice(_, len_opt) = v.ty {
                let (arr, off, ln) = match &v.code {
                    Code::Slice(a, o, l) => (a.clone(), o.clone(), l.clone()),
                    _ => unreachable!(),
                };
                let len = len_opt.ok_or_else(|| {
                    Refusal::new("4012", "binary_to_list/1 on unsupported value".to_string())
                })?;
                let parts: Vec<String> = (0..len)
                    .map(|i| format!("{}[{} + {}]", arr, off, i))
                    .collect();
                return Ok(Val::new(
                    Code::Pair(format!("[{}]", parts.join(", ")), ln),
                    Ty::List(Box::new(Ty::I64), len),
                    v.statik.clone(),
                ));
            }
            if matches!(v.ty, Ty::List(_, _)) {
                return Ok(v);
            }
            return Err(Refusal::new(
                "4012",
                "binary_to_list/1 on unsupported value".to_string(),
            ));
        }
        if matches!(
            name.as_str(),
            "is_integer" | "is_float" | "is_atom" | "is_list" | "is_tuple" | "is_binary"
        ) {
            return Err(Refusal::new(
                "4012",
                "type test outside guard".to_string(),
            ));
        }
        if name == "self" {
            return Err(Refusal::new(
                "3002",
                "self() outside actor lowering".to_string(),
            ));
        }
        if name == "spawn" {
            return Err(Refusal::new(
                "3002",
                "spawn handled by actor lowering".to_string(),
            ));
        }
        // G5: link/monitor/trap_exit/exit (main/0 straight-line
        // only; collect_mb refuses every other placement, 3004).
        // Inside a round body exit/1 is skipped by lower_mb_round
        // (its status is the clause exit status), so reaching here
        // in a round is a nested exit -> 3004 via clause_exit_status
        // pre-scan; here it can only be main/0 -> 4009.
        if module.is_none() {
            match name.as_str() {
                "link" | "unlink" | "monitor" | "demonitor" | "process_flag" => {
                    return self.lower_link_family(name, args, env, w);
                }
                "exit" => {
                    if self.mb_in_round {
                        return Ok(Val::new(
                            Code::Str("0".to_string()),
                            Ty::I64,
                            Some(Value::Int(0)),
                        ));
                    }
                    return Err(Refusal::new(
                        "4009",
                        "exit/1 only in actor server body".to_string(),
                    ));
                }
                _ => {}
            }
        }
        let key: FnKey = (name.clone(), args.len());
        if !self.has_fn(&key) {
            return Err(Refusal::new(
                "4011",
                format!("unknown function {}/{}", name, args.len()),
            ));
        }
        let info = self.fn_info(&key).clone();
        let arg_pairs: Vec<(usize, Node)> =
            args.iter().enumerate().map(|(j, a)| (j, a.clone())).collect();
        self.lower_local_call(&info, &arg_pairs, env, w, atoms)
    }

    pub(crate) fn zero_lit(&self, t: &Ty) -> String {
        if *t == Ty::F64 {
            "0.0".to_string()
        } else if *t == Ty::Bool {
            "false".to_string()
        } else {
            "0".to_string()
        }
    }

}
