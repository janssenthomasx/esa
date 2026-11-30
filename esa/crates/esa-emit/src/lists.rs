//! Lists higher-order forms (split out of forms.rs in G7:
//! the file had hit the 700-line hard limit). Mirrors Python
//! _lower_lists_sum/_lower_lists_foldl and the G4
//! lists:map/filter driver.
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::value::{ type_of_value, Env };
use esa_ast::{ Code, Node, Refusal, Ty, Val, Value };

impl Translator {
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
}
