//! List-recursion function lowering (mirrors Python
//! _lower_listrec_fn/_lower_builder_body/_lower_builder_tail/
//! _check_tail_call/_subst_rec_call).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::{ CaseClause, Code, FnClause, FnInfo, FnKey, Node, Refusal, Ty, Val };
use esa_ast::ty::{ sla_type };
use std::collections::{ HashMap };

impl Translator {
    pub(crate) fn lower_listrec_fn(
        &mut self,
        key: &FnKey,
        info: &FnInfo,
        out: &mut Writer,
    ) -> Result<(), Refusal> {
        let clauses = self.module.get_func(key).unwrap().clone();
        let plist = info.param_types.clone();
        let mut list_idx: Option<usize> = None;
        for (j, t) in plist.iter().enumerate() {
            if matches!(t, Ty::List(_, _)) {
                list_idx = Some(j);
                break;
            }
        }
        let list_idx = list_idx.ok_or_else(|| {
            Refusal::new("4012", "listrec function without a list param".to_string())
        })?;
        let names = self.sla_param_names(key, info);
        let arr_name = names[list_idx].clone();
        let out_name = info.out_struct.clone().unwrap();
        let (et, n) = match &plist[list_idx] {
            Ty::List(e, n) => ((**e).clone(), *n),
            _ => unreachable!(),
        };
        out.open(&format!(
            "fn {}_rec({}: [{}; {}], i: i64, out: {}) -> {}",
            key.0,
            arr_name,
            sla_type(&et)?,
            n,
            out_name,
            out_name
        ));
        out.open(&format!("if i >= len({})", arr_name));
        out.w("return out;");
        out.close();
        let mut base: Option<&FnClause> = None;
        let mut rec: Option<&FnClause> = None;
        for cl in &clauses {
            let lpats: Vec<&Node> = cl
                .args
                .iter()
                .filter(|a| matches!(a, Node::List { .. }))
                .collect();
            if lpats.is_empty() {
                base = Some(cl);
                continue;
            }
            let (items, tail) = match lpats[0] {
                Node::List { items, tail } => (items, tail),
                _ => unreachable!(),
            };
            if items.is_empty() && tail.is_none() {
                base = Some(cl);
            } else {
                rec = Some(cl);
            }
        }
        let rec = rec.ok_or_else(|| {
            Refusal::new("4012", "list recursion without a cons clause".to_string())
        })?;
        if let Some(b) = base {
            let ok = b.body.len() == 1
                && matches!(&b.body[0], Node::List { items, tail } if items.is_empty() && tail.is_none());
            if !ok {
                return Err(Refusal::new(
                    "4012",
                    "listrec base clause must return []".to_string(),
                ));
            }
        }
        let lpat = rec
            .args
            .iter()
            .find(|a| matches!(a, Node::List { .. }))
            .unwrap()
            .clone();
        let mut env: VEnv = HashMap::new();
        for (j, t) in plist.iter().enumerate() {
            if j == list_idx {
                continue;
            }
            env.insert(
                names[j].clone(),
                Val::new(Code::Str(names[j].clone()), t.clone(), None),
            );
        }
        let (litems, ltail) = match &lpat {
            Node::List { items, tail } => (items, tail),
            _ => unreachable!(),
        };
        if !litems.is_empty() {
            if let Node::Var(v) = &litems[0] {
                if v != "_" {
                    env.insert(
                        v.clone(),
                        Val::new(
                            Code::Str(format!("{}[i]", arr_name)),
                            et.clone(),
                            None,
                        ),
                    );
                }
            }
        }
        let tail_name = match ltail {
            Some(t) => match &**t {
                Node::Var(v) => Some(v.clone()),
                _ => None,
            },
            None => None,
        };
        self.lower_builder_body(
            &rec.body,
            &mut env,
            out,
            info,
            key,
            &arr_name,
            &out_name,
            tail_name.as_deref(),
        )?;
        out.close_nosemi();
        out.w("");
        Ok(())
    }

    pub(crate) fn lower_builder_body(
        &mut self,
        body: &[Node],
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        key: &FnKey,
        arr_name: &str,
        out_name: &str,
        tail_name: Option<&str>,
    ) -> Result<(), Refusal> {
        for stmt in &body[..body.len() - 1] {
            self.lower_stmt(stmt, env, w, info, &HashMap::new())?;
        }
        self.lower_builder_tail(
            &body[body.len() - 1],
            env,
            w,
            info,
            key,
            arr_name,
            out_name,
            tail_name,
        )
    }

    pub(crate) fn lower_builder_tail(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        key: &FnKey,
        arr_name: &str,
        out_name: &str,
        tail_name: Option<&str>,
    ) -> Result<(), Refusal> {
        let _ = out_name;
        if let Node::Call { module, name, .. } = node {
            if module.is_none() && name == &key.0 {
                self.check_tail_call(node, key, tail_name)?;
                w.w(&format!("return {}_rec({}, i + 1, out);", key.0, arr_name));
                return Ok(());
            }
        }
        if let Node::List { items, tail } = node {
            if let Some(t) = tail {
                if let Node::Call { module, name, .. } = &**t {
                    if module.is_none() && name == &key.0 {
                        self.check_tail_call(t, key, tail_name)?;
                        if items.len() != 1 {
                            return Err(Refusal::new(
                                "4012",
                                "cons with multiple heads not supported".to_string(),
                            ));
                        }
                        let atoms = info.atom_codes.clone();
                        let xv = self.lower_expr(&items[0], env, w, Some(&atoms), None)?;
                        let out_fields = self.struct_fields(info.out_struct.as_ref().unwrap())?;
                        let vet = match &out_fields[0].1 {
                            Ty::List(e, _) => (**e).clone(),
                            _ => unreachable!(),
                        };
                        let xv = self.coerce(&xv, &vet)?;
                        w.w(&format!("out.vals[out.n] = {};", xv.code.as_str()));
                        w.w("out.n = out.n + 1;");
                        w.w(&format!("return {}_rec({}, i + 1, out);", key.0, arr_name));
                        return Ok(());
                    }
                }
            }
        }
        if let Node::Case { expr, clauses } = node {
            let atoms = info.atom_codes.clone();
            let scr = self.lower_expr(expr, env, w, Some(&atoms), None)?;
            let mut first = true;
            for (ci, cl) in clauses.iter().enumerate() {
                let (conds, mut env2) =
                    self.case_clause(cl, &scr, env, info, &HashMap::new())?;
                if first {
                    w.open(&format!(
                        "if {}",
                        if conds.is_empty() {
                            "true".to_string()
                        } else {
                            conds.join(" && ")
                        }
                    ));
                    first = false;
                } else if conds.is_empty() {
                    // G14 (C5): a catch-all that is not last cannot
                    // be an `else` (see case.rs lower_case_return);
                    // emit `else if true` so later clauses keep
                    // their chain.
                    if ci + 1 == clauses.len() {
                        w.else_();
                    } else {
                        w.else_if("true");
                    }
                } else {
                    w.else_if(&conds.join(" && "));
                }
                self.lower_builder_body(
                    &cl.body,
                    &mut env2,
                    w,
                    info,
                    key,
                    arr_name,
                    out_name,
                    tail_name,
                )?;
            }
            w.close();
            w.w(&format!("return {}_rec({}, i + 1, out);", key.0, arr_name));
            return Ok(());
        }
        Err(Refusal::new(
            "4012",
            "listrec tail must be f(T), [X|f(T)] or case".to_string(),
        ))
    }

    pub(crate) fn check_tail_call(
        &self,
        node: &Node,
        _key: &FnKey,
        tail_name: Option<&str>,
    ) -> Result<(), Refusal> {
        let args = match node {
            Node::Call { args, .. } => args,
            _ => unreachable!(),
        };
        if let Some(tn) = tail_name {
            if args.iter().any(|a| matches!(a, Node::Var(v) if v == tn)) {
                return Ok(());
            }
            return Err(Refusal::new(
                "4012",
                "recursive call is not on the tail".to_string(),
            ));
        }
        for a in args {
            if matches!(a, Node::Var(_)) {
                return Ok(());
            }
        }
        Err(Refusal::new(
            "4012",
            "recursive call is not on the tail".to_string(),
        ))
    }

    /// Replace the recursive call f(T[, ...]) in node with {'k': 'acc'}.
    /// (Ported for completeness; the Python original defines it but the
    /// listrec lowering path in v1 does not call it.)
    #[allow(dead_code)]

    pub(crate) fn subst_rec_call(&self, node: &Node, key: &FnKey, lpat: &Node) -> Result<Node, Refusal> {
        if let Node::Call { module, name, args } = node {
            if module.is_none() && name == &key.0 {
                let tail_name = match lpat {
                    Node::List { tail: Some(t), .. } => match &**t {
                        Node::Var(v) => Some(v.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(tn) = tail_name {
                    if args.iter().any(|a| matches!(a, Node::Var(v) if v == &tn)) {
                        return Ok(Node::Acc);
                    }
                }
                return Err(Refusal::new(
                    "4012",
                    "recursive call is not on the tail".to_string(),
                ));
            }
        }
        self.subst_children(node, key, lpat)
    }

    #[allow(dead_code)]

    pub(crate) fn subst_children(&self, node: &Node, key: &FnKey, lpat: &Node) -> Result<Node, Refusal> {
        let sub = |n: &Node| self.subst_rec_call(n, key, lpat);
        let sub_many = |ns: &[Node]| -> Result<Vec<Node>, Refusal> {
            ns.iter().map(sub).collect()
        };
        Ok(match node {
            Node::Tuple(items) => Node::Tuple(sub_many(items)?),
            Node::List { items, tail } => Node::List {
                items: sub_many(items)?,
                tail: match tail {
                    Some(t) => Some(Box::new(sub(t)?)),
                    None => None,
                },
            },
            Node::Bin { segs } => Node::Bin { segs: sub_many(segs)? },
            Node::BinSeg { e, size, typ } => Node::BinSeg {
                e: Box::new(sub(e)?),
                size: size.clone(),
                typ: typ.clone(),
            },
            Node::Call { module, name, args } => Node::Call {
                module: module.clone(),
                name: name.clone(),
                args: sub_many(args)?,
            },
            Node::BinOp { op, l, r } => Node::BinOp {
                op: op.clone(),
                l: Box::new(sub(l)?),
                r: Box::new(sub(r)?),
            },
            Node::UnOp { op, e } => Node::UnOp {
                op: op.clone(),
                e: Box::new(sub(e)?),
            },
            Node::Case { expr, clauses } => Node::Case {
                expr: Box::new(sub(expr)?),
                clauses: clauses
                    .iter()
                    .map(|c| {
                        Ok(CaseClause {
                            from_if: c.from_if,
                            integer_case_guards: c.integer_case_guards,
                            pat: sub(&c.pat)?,
                            guard: match &c.guard {
                                Some(g) => Some(sub_many(g)?),
                                None => None,
                            },
                            body: sub_many(&c.body)?,
                        })
                    })
                    .collect::<Result<_, _>>()?,
            },
            Node::Match { pat, expr } => Node::Match {
                pat: Box::new(sub(pat)?),
                expr: Box::new(sub(expr)?),
            },
            Node::Comp { expr, gens } => Node::Comp {
                expr: Box::new(sub(expr)?),
                gens: gens
                    .iter()
                    .map(|(p, s)| {
                        Ok((
                            match p {
                                Some(p) => Some(sub(p)?),
                                None => None,
                            },
                            sub(s)?,
                        ))
                    })
                    .collect::<Result<_, _>>()?,
            },
            Node::Fun { params, body } => Node::Fun {
                params: sub_many(params)?,
                body: sub_many(body)?,
            },
            Node::Receive { clauses, after } => Node::Receive {
                clauses: clauses
                    .iter()
                    .map(|c| {
                        Ok(CaseClause {
                            from_if: c.from_if,
                            integer_case_guards: c.integer_case_guards,
                            pat: sub(&c.pat)?,
                            guard: match &c.guard {
                                Some(g) => Some(sub_many(g)?),
                                None => None,
                            },
                            body: sub_many(&c.body)?,
                        })
                    })
                    .collect::<Result<_, _>>()?,
                after: match after {
                    Some(a) => Some(Box::new(esa_ast::ReceiveAfter {
                        timeout: sub(&a.timeout)?,
                        body: sub_many(&a.body)?,
                    })),
                    None => None,
                },
            },
            Node::Try {
                body,
                of_clauses,
                catch_body,
            } => Node::Try {
                body: sub_many(body)?,
                of_clauses: of_clauses
                    .iter()
                    .map(|c| {
                        Ok(CaseClause {
                            from_if: c.from_if,
                            integer_case_guards: c.integer_case_guards,
                            pat: sub(&c.pat)?,
                            guard: match &c.guard {
                                Some(g) => Some(sub_many(g)?),
                                None => None,
                            },
                            body: sub_many(&c.body)?,
                        })
                    })
                    .collect::<Result<Vec<_>, Refusal>>()?,
                catch_body: sub_many(catch_body)?,
            },
            Node::Send { to, msg } => Node::Send {
                to: Box::new(sub(to)?),
                msg: Box::new(sub(msg)?),
            },
            Node::Begin { body } => Node::Begin { body: sub_many(body)? },
            other => other.clone(),
        })
    }

}
