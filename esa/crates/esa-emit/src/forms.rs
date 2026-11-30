//! Special expression forms (mirrors Python _lower_bin/
//! _lower_comp/_lower_lists_sum/_lower_lists_foldl/
//! _lower_send/_lower_try).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::value::{ type_of_value, Env };
use esa_ast::{ BinSize, Code, Node, Refusal, Ty, Val, Value };

impl Translator {
    pub(crate) fn lower_bin(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        if let Ok(raw) = self.ev.ev(node, &mut Env::new()) {
            if let Value::Bytes(bs) = raw {
                let arr = format!(
                    "[{}]",
                    bs.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", ")
                );
                return Ok(Val::new(
                    Code::Pair(arr, bs.len().to_string()),
                    Ty::List(Box::new(Ty::I64), bs.len()),
                    Some(Value::List(bs.iter().map(|b| Value::Int(*b as i64)).collect())),
                ));
            }
        }
        let b = self.tmp();
        w.w(&format!("let {} = bytes_new();", b));
        let mut cur = b;
        let segs = match node {
            Node::Bin { segs } => segs,
            _ => unreachable!(),
        };
        for seg in segs {
            if let Node::BinStr(s) = seg {
                let src = self.tmp();
                w.w(&format!("let {} = format(\"{}\");", src, s));
                let nb = self.tmp();
                w.w(&format!("let {} = bytes_from_str(&{});", nb, src));
                let nc = self.tmp();
                w.w(&format!(
                    "let {} = bytes_concat(&{}, &{});",
                    nc, cur, nb
                ));
                cur = nc;
                continue;
            }
            let (e, size, typ) = match seg {
                Node::BinSeg { e, size, typ } => (e, size, typ),
                _ => unreachable!(),
            };
            let v = self.lower_expr(e, env, w, None, None)?;
            if typ == "binary" {
                if v.ty == Ty::Bytes {
                    let nc = self.tmp();
                    w.w(&format!(
                        "let {} = bytes_concat(&{}, &{});",
                        nc,
                        cur,
                        v.code.as_str()
                    ));
                    cur = nc;
                } else if let Ty::List(_, n) = v.ty {
                    let arr = match &v.code {
                        Code::Pair(a, _) => a.clone(),
                        _ => v.code.as_str().to_string(),
                    };
                    for i in 0..n {
                        let nb = self.tmp();
                        w.w(&format!(
                            "let {} = bytes_push(&{}, ({}[{}] as u8));",
                            nb, cur, arr, i
                        ));
                        cur = nb;
                    }
                } else {
                    return Err(Refusal::new(
                        "4012",
                        "binary segment not bytes/list".to_string(),
                    ));
                }
                continue;
            }
            let size_n: usize = match size {
                BinSize::None => 8,
                BinSize::Var(_) => {
                    return Err(Refusal::new(
                        "4004",
                        "variable-size integer segment in construction".to_string(),
                    ));
                }
                BinSize::Lit(n) => *n as usize,
            };
            if size_n == 8 {
                let nb = self.tmp();
                w.w(&format!(
                    "let {} = bytes_push(&{}, ({} as u8));",
                    nb,
                    cur,
                    v.code.as_str()
                ));
                cur = nb;
            } else if size_n == 16 {
                for part in [
                    format!("({} / 256)", v.code.as_str()),
                    format!("({} % 256)", v.code.as_str()),
                ] {
                    let nb = self.tmp();
                    w.w(&format!(
                        "let {} = bytes_push(&{}, ({} as u8));",
                        nb, cur, part
                    ));
                    cur = nb;
                }
            } else {
                return Err(Refusal::new(
                    "4004",
                    format!("integer segment size {}", size_n),
                ));
            }
        }
        Ok(Val::new(Code::Str(cur), Ty::Bytes, None))
    }

    pub(crate) fn lower_comp(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let (expr, gens) = match node {
            Node::Comp { expr, gens } => (expr, gens),
            _ => unreachable!(),
        };
        if gens[0].0.is_none() || gens[1..].iter().any(|g| g.0.is_some()) {
            return Err(Refusal::new(
                "4005",
                "only single-generator comprehensions".to_string(),
            ));
        }
        let (pat, src) = &gens[0];
        let pat = pat.clone().unwrap();
        let filters: Vec<Node> = gens[1..].iter().map(|g| g.1.clone()).collect();
        let srcv = self.lower_expr(src, env, w, atoms, None)?;
        if !matches!(srcv.ty, Ty::List(_, _)) {
            return Err(Refusal::new(
                "4005",
                "comprehension over non-list".to_string(),
            ));
        }
        let (arr, ln) = match &srcv.code {
            Code::Pair(a, l) => (a.clone(), l.clone()),
            _ => {
                // A list parameter arrives as a bare name, not an
                // (array, length) pair: refuse loudly instead of
                // panicking (G4: list-typed scalar function params
                // have no array representation).
                return Err(Refusal::new(
                    "4012",
                    "list value is not an array pair".to_string(),
                ));
            }
        };
        let (et, n) = match &srcv.ty {
            Ty::List(e, n) => ((**e).clone(), *n),
            _ => unreachable!(),
        };
        let out = self.tmp();
        let cnt = self.tmp();
        let idx = self.tmp();
        let zero = if et == Ty::I64 { "0" } else { "0.0" };
        w.w(&format!(
            "let {} = [{}];",
            out,
            vec![zero; n].join(", ")
        ));
        w.w(&format!("let {} = 0;", cnt));
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} < {}", idx, ln));
        let mut env2 = env.clone();
        if let Node::Var(v) = &pat {
            if v != "_" {
                env2.insert(
                    v.clone(),
                    Val::new(
                        Code::Str(format!("{}[{}]", arr, idx)),
                        et.clone(),
                        None,
                    ),
                );
            }
        } else {
            return Err(Refusal::new(
                "4005",
                "comprehension pattern must be a var".to_string(),
            ));
        }
        let mut conds: Vec<String> = Vec::new();
        for f in &filters {
            let fv = self.lower_expr(f, &mut env2, w, atoms, None)?;
            conds.push(fv.code.as_str().to_string());
        }
        if !conds.is_empty() {
            w.open(&format!("if {}", conds.join(" && ")));
        }
        let mv = self.lower_expr(expr, &mut env2, w, atoms, None)?;
        w.w(&format!("{}[{}] = {};", out, cnt, mv.code.as_str()));
        w.w(&format!("{} = {} + 1;", cnt, cnt));
        if !conds.is_empty() {
            w.close();
        }
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        let static_v = self.ev.ev(node, &mut Env::new()).ok();
        Ok(Val::new(
            Code::Pair(out, cnt),
            Ty::List(Box::new(mv.ty), n),
            static_v,
        ))
    }

    pub(crate) fn lower_lists_sum(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let args = match node {
            Node::Call { args, .. } => args,
            _ => unreachable!(),
        };
        let arg = &args[0];
        if let Node::Comp { expr, gens } = arg {
            if gens[0].0.is_none() || gens[1..].iter().any(|g| g.0.is_some()) {
                return Err(Refusal::new(
                    "4005",
                    "only single-generator comprehensions".to_string(),
                ));
            }
            let (pat, src) = &gens[0];
            let pat = pat.clone().unwrap();
            let filters: Vec<Node> = gens[1..].iter().map(|g| g.1.clone()).collect();
            let srcv = self.lower_expr(src, env, w, atoms, None)?;
            let (arr, ln) = match &srcv.code {
                Code::Pair(a, l) => (a.clone(), l.clone()),
                _ => {
                    return Err(Refusal::new(
                        "4012",
                        "list value is not an array pair".to_string(),
                    ));
                }
            };
            let et = match &srcv.ty {
                Ty::List(e, _) => (**e).clone(),
                _ => unreachable!(),
            };
            let s = self.tmp();
            let idx = self.tmp();
            w.w(&format!("let {} = 0;", s));
            w.w(&format!("let {} = 0;", idx));
            w.open(&format!("while {} < {}", idx, ln));
            let mut env2 = env.clone();
            if let Node::Var(v) = &pat {
                if v != "_" {
                    env2.insert(
                        v.clone(),
                        Val::new(
                            Code::Str(format!("{}[{}]", arr, idx)),
                            et,
                            None,
                        ),
                    );
                }
            }
            let mut conds: Vec<String> = Vec::new();
            for f in &filters {
                let fv = self.lower_expr(f, &mut env2, w, atoms, None)?;
                conds.push(fv.code.as_str().to_string());
            }
            if !conds.is_empty() {
                w.open(&format!("if {}", conds.join(" && ")));
            }
            let mv = self.lower_expr(expr, &mut env2, w, atoms, None)?;
            w.w(&format!("{} = {} + {};", s, s, mv.code.as_str()));
            if !conds.is_empty() {
                w.close();
            }
            w.w(&format!("{} = {} + 1;", idx, idx));
            w.close_nosemi();
            let static_v = self.ev.ev(node, &mut Env::new()).ok();
            return Ok(Val::new(Code::Str(s), Ty::I64, static_v));
        }
        let v = self.lower_expr(arg, env, w, atoms, None)?;
        if !matches!(v.ty, Ty::List(_, _)) {
            return Err(Refusal::new(
                "4012",
                "lists:sum/1 on non-list".to_string(),
            ));
        }
        let (arr, ln) = match &v.code {
            Code::Pair(a, l) => (a.clone(), l.clone()),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "list value is not an array pair".to_string(),
                ));
            }
        };
        let s = self.tmp();
        let idx = self.tmp();
        w.w(&format!("let {} = 0;", s));
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} < {}", idx, ln));
        w.w(&format!("{} = {} + {}[{}];", s, s, arr, idx));
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        Ok(Val::new(Code::Str(s), Ty::I64, None))
    }

    /// Resolve the fun argument of a lists higher-order call (G4 item
    /// 3): an inline `fun(...) -> ... end`, or a `fun name/arity`
    /// capture of a single-clause named function (its body is inlined
    /// at each call site). A capture of a multi-clause function is
    /// refused 4007, as is any non-fun argument.
    fn resolve_fun_arg(
        &self,
        fun: &Node,
        arity: usize,
        fname: &str,
    ) -> Result<(Vec<Node>, Vec<Node>), Refusal> {
        match fun {
            Node::Fun { params, body } if params.len() == arity => {
                Ok((params.clone(), body.clone()))
            }
            Node::Fun { .. } => Err(Refusal::new(
                "4007",
                format!("{} needs a {}-arity fun", fname, arity),
            )),
            Node::FunRef { name, arity: a } if *a as usize == arity => {
                let key = (name.clone(), *a as usize);
                let clauses = match self.module.get_func(&key) {
                    Some(c) => c.clone(),
                    None => {
                        return Err(Refusal::new(
                            "4007",
                            format!("fun reference to unknown function {}/{}", name, a),
                        ))
                    }
                };
                if clauses.len() != 1 {
                    return Err(Refusal::new(
                        "4007",
                        "fun capture of multi-clause function not supported".to_string(),
                    ));
                }
                Ok((clauses[0].args.clone(), clauses[0].body.clone()))
            }
            Node::FunRef { .. } => Err(Refusal::new(
                "4007",
                format!("{} needs a {}-arity fun", fname, arity),
            )),
            _ => Err(Refusal::new(
                "4007",
                format!("{} with non-fun", fname),
            )),
        }
    }

    /// Result element type of a 1-arity fun applied to an element of
    /// type `et`: evaluate the body once on a dummy element of that
    /// type. Falls back to `et` when the body cannot be evaluated
    /// statically (e.g. it matches on the element's value shape).
    fn fun_result_type(&mut self, params: &[Node], body: &[Node], et: &Ty) -> Ty {
        let dummy = match et {
            Ty::I64 => Value::Int(0),
            Ty::F64 => Value::Float(0.0),
            _ => return et.clone(),
        };
        let param = match params.first() {
            Some(Node::Var(v)) if v != "_" => v.clone(),
            _ => return et.clone(),
        };
        let mut fenv = Env::new();
        fenv.insert(param, dummy);
        match self.ev.ev_body(body, &mut fenv) {
            Ok(v) => type_of_value(&v).unwrap_or_else(|_| et.clone()),
            Err(_) => et.clone(),
        }
    }

    /// The shared while-loop driver for lists:map/2 and lists:filter/2
    /// (G4 item 3): binds the fun param to the current element, lowers
    /// the fun body per element, and returns the list value plus the
    /// result element type. `collect` decides, per element, whether the
    /// element (filter) or the body value (map) is stored.
    fn lower_lists_higher_order(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
        arity_name: &str,
        map: bool,
    ) -> Result<Val, Refusal> {
        let args = match node {
            Node::Call { args, .. } => args,
            _ => unreachable!(),
        };
        let (fun, lst) = (&args[0], &args[1]);
        let (params, body) = self.resolve_fun_arg(fun, 1, arity_name)?;
        let param = match &params[0] {
            Node::Var(v) => v.clone(),
            _ => {
                return Err(Refusal::new(
                    "4007",
                    format!("{} fun param must be a var", arity_name),
                ))
            }
        };
        let lv = self.lower_expr(lst, env, w, atoms, None)?;
        let (et, n) = match &lv.ty {
            Ty::List(e, n) => ((**e).clone(), *n),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    format!("{} on non-list", arity_name),
                ))
            }
        };
        let (arr, ln) = match &lv.code {
            Code::Pair(a, l) => (a.clone(), l.clone()),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "list value is not an array pair".to_string(),
                ))
            }
        };
        // Result element type: map transforms it, filter keeps it.
        let ret_et = if map {
            self.fun_result_type(&params, &body, &et)
        } else {
            et.clone()
        };
        let zero = match ret_et {
            Ty::I64 => "0",
            Ty::F64 => "0.0",
            Ty::Bool => "false",
            _ => {
                return Err(Refusal::new(
                    "4012",
                    format!("{} result type not supported", arity_name),
                ))
            }
        };
        let out = self.tmp();
        let cnt = self.tmp();
        let idx = self.tmp();
        w.w(&format!(
            "let {} = [{}];",
            out,
            vec![zero; n].join(", ")
        ));
        w.w(&format!("let {} = 0;", cnt));
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} < {}", idx, ln));
        let mut env2 = env.clone();
        if param != "_" {
            env2.insert(
                param.clone(),
                Val::new(Code::Str(format!("{}[{}]", arr, idx)), et, None),
            );
        }
        for e in &body[..body.len() - 1] {
            self.lower_expr(e, &mut env2, w, atoms, None)?;
        }
        let last = self.lower_expr(&body[body.len() - 1], &mut env2, w, atoms, None)?;
        if !matches!(last.code, Code::Str(_)) {
            return Err(Refusal::new(
                "4012",
                format!("{} fun body value is not a scalar", arity_name),
            ));
        }
        if map {
            w.w(&format!("{}[{}] = {};", out, cnt, last.code.as_str()));
            w.w(&format!("{} = {} + 1;", cnt, cnt));
        } else {
            w.open(&format!("if {}", last.code.as_str()));
            w.w(&format!("{}[{}] = {}[{}];", out, cnt, arr, idx));
            w.w(&format!("{} = {} + 1;", cnt, cnt));
            w.close();
        }
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        let static_v = self.ev.ev(node, &mut Env::new()).ok();
        Ok(Val::new(
            Code::Pair(out, cnt),
            Ty::List(Box::new(ret_et), n),
            static_v,
        ))
    }

    pub(crate) fn lower_lists_map(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        self.lower_lists_higher_order(node, env, w, atoms, "lists:map/2", true)
    }

    pub(crate) fn lower_lists_filter(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        self.lower_lists_higher_order(node, env, w, atoms, "lists:filter/2", false)
    }

    pub(crate) fn lower_lists_foldl(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let args = match node {
            Node::Call { args, .. } => args,
            _ => unreachable!(),
        };
        let (fun, acc, lst) = (&args[0], &args[1], &args[2]);
        // G4 item 3: foldl also accepts a `fun name/arity` capture now.
        let (params, body) = self.resolve_fun_arg(fun, 2, "lists:foldl/3")?;
        let lv = self.lower_expr(lst, env, w, atoms, None)?;
        if !matches!(lv.ty, Ty::List(_, _)) {
            return Err(Refusal::new(
                "4012",
                "lists:foldl/3 on non-list".to_string(),
            ));
        }
        let (arr, ln) = match &lv.code {
            Code::Pair(a, l) => (a.clone(), l.clone()),
            _ => {
                return Err(Refusal::new(
                    "4012",
                    "list value is not an array pair".to_string(),
                ));
            }
        };
        let et = match &lv.ty {
            Ty::List(e, _) => (**e).clone(),
            _ => unreachable!(),
        };
        let av = self.lower_expr(acc, env, w, atoms, None)?;
        let accv = self.tmp();
        let idx = self.tmp();
        w.w(&format!("let {} = {};", accv, av.code.as_str()));
        w.w(&format!("let {} = 0;", idx));
        w.open(&format!("while {} < {}", idx, ln));
        let mut env2 = env.clone();
        if let Node::Var(v) = &params[0] {
            if v != "_" {
                env2.insert(
                    v.clone(),
                    Val::new(Code::Str(accv.clone()), av.ty.clone(), None),
                );
            }
        }
        if let Node::Var(v) = &params[1] {
            if v != "_" {
                env2.insert(
                    v.clone(),
                    Val::new(
                        Code::Str(format!("{}[{}]", arr, idx)),
                        et,
                        None,
                    ),
                );
            }
        }
        for e in &body[..body.len() - 1] {
            self.lower_expr(e, &mut env2, w, atoms, None)?;
        }
        let last = self.lower_expr(&body[body.len() - 1], &mut env2, w, atoms, None)?;
        w.w(&format!("{} = {};", accv, last.code.as_str()));
        w.w(&format!("{} = {} + 1;", idx, idx));
        w.close_nosemi();
        let static_v = self.ev.ev(node, &mut Env::new()).ok();
        Ok(Val::new(Code::Str(accv), av.ty, static_v))
    }

    pub(crate) fn lower_send(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let _ = atoms;
        let to = match node {
            Node::Send { to, .. } => to,
            _ => unreachable!(),
        };
        if let Node::Var(v) = &**to {
            // G5: reply send inside a round body (From ! Msg where
            // From was bound by the receive pattern) -> caller box.
            if self.mb_in_round && self.mb_reply_vars.contains(v) {
                return self.lower_mb_reply(node, env, w);
            }
            if let Some((_, (srv, cargs))) =
                self.spawn_map.iter().find(|(n, _)| n == v)
            {
                let srv = srv.clone();
                let key = (srv.clone(), cargs.len());
                // G5: send to a mailbox server -> enqueue + round.
                if self.is_mb_server(&key) {
                    return self.lower_mb_send(node, env, w, v, &key);
                }
                w.w(&format!(
                    "// SEQ-SIM: {} ! msg -> direct {}_round() call (diagnostic 3001)",
                    v, srv
                ));
                w.w(&format!("{}_round();", srv));
                return Ok(Val::new(
                    Code::Str("0".to_string()),
                    Ty::I64,
                    Some(Value::Int(0)),
                ));
            }
        }
        Err(Refusal::new("3002", "send to unknown pid".to_string()))
    }

    pub fn lower_try(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<Val, Refusal> {
        let body = match node {
            Node::Try { body, .. } => body,
            _ => unreachable!(),
        };
        let (a, b) = if body.len() == 1 {
            if let Node::BinOp { op, l, r } = &body[0] {
                if op == "div" {
                    (l.clone(), r.clone())
                } else {
                    return Err(Refusal::new(
                        "4006",
                        "only try A div B catch error:badarith".to_string(),
                    ));
                }
            } else {
                return Err(Refusal::new(
                    "4006",
                    "only try A div B catch error:badarith".to_string(),
                ));
            }
        } else {
            return Err(Refusal::new(
                "4006",
                "only try A div B catch error:badarith".to_string(),
            ));
        };
        // divisor first (mirrors Python)
        let bv = self.lower_expr(&b, env, w, atoms, None)?;
        let av = self.lower_expr(&a, env, w, atoms, None)?;
        let sv = self.ev.ev(node, &mut Env::new()).ok();
        let tmp = self.tmp();
        w.w(&format!("let {} = 0;", tmp));
        w.open(&format!("if {} != 0", bv.code.as_str()));
        w.w(&format!(
            "{} = {} / {};",
            tmp,
            av.code.as_str(),
            bv.code.as_str()
        ));
        w.close();
        if let Some(sv) = &sv {
            if let Ok(txt) = esa_ast::value::render_erlang(sv) {
                w.w(&format!("// NOTE: catch value is {} (static path)", txt));
            }
        }
        let typ = match &sv {
            Some(sv) => type_of_value(sv).unwrap_or(Ty::I64),
            None => Ty::I64,
        };
        Ok(Val::new(Code::Str(tmp), typ, sv))
    }

}
