//! Statement + return lowering (lower_stmt, lower_return, ret_code,
//! lower_return_value, build_return_struct). Split out of fnlower.rs
//! (700-line file cap).
use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::{ FnInfo, Node, Refusal, Ty, Val, Value };
use std::collections::HashMap;

impl Translator {
    pub fn lower_stmt(
        &mut self,
        stmt: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        if let Node::Match { pat, expr } = stmt {
            // G7 item B: receive-as-value in an mb-client function:
            // the mailbox is the caller's mb (mb_caller_var), and the
            // receive does not wait (a client cannot drive rounds,
            // and no new message can arrive while main is inside the
            // client call). In main/0 this arm is not reached
            // (lower_main_stmt handles receive-value matches first),
            // and mb_in_main guards against it.
            if let Node::Receive { clauses, after } = &**expr {
                if !self.mb_in_main {
                    if let Some(mbvar) = self.mb_caller_var.clone() {
                        let v = self.lower_mb_receive_value(
                            clauses, after, env, w, info, dual, &mbvar, false,
                        )?;
                        let atoms = info.atom_codes.clone();
                        self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
                        return Ok(());
                    }
                }
            }
            let atoms = info.atom_codes.clone();
            let v = self.lower_expr(expr, env, w, Some(&atoms), None)?;
            self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
            return Ok(());
        }
        if let Node::Call { module, name, .. } = stmt {
            if module.as_deref() == Some("io") && name == "format" {
                self.lower_print_stmt(stmt, env, w, info, None)?;
                return Ok(());
            }
        }
        if let Node::Case { .. } = stmt {
            self.lower_case_stmt(stmt, env, w, info, dual)?;
            return Ok(());
        }
        if let Node::Send { .. } = stmt {
            let atoms = info.atom_codes.clone();
            self.lower_expr(stmt, env, w, Some(&atoms), None)?;
            return Ok(());
        }
        if let Node::Receive { clauses, after } = stmt {
            if self.mb_uses {
                if self.mb_in_main {
                    self.lower_mb_receive_main(clauses, after, env, w, info, dual)?;
                } else {
                    return Err(Refusal::new(
                        "3003",
                        "receive in non-main function not supported when module uses mailboxes"
                            .to_string(),
                    ));
                }
                return Ok(());
            }
            if after.is_some() {
                // A receive with `after` in a client/scalar function:
                // the parser accepts it (Stage 1) but collect_mb only
                // scans main/servers, so this module is not an mb
                // module. Refuse loudly instead of silently dropping
                // the after (3003).
                return Err(Refusal::new(
                    "3003",
                    "receive with after outside mailbox subset".to_string(),
                ));
            }
            if clauses.len() != 1 {
                return Err(Refusal::new(
                    "3002",
                    "multi-clause receive outside sim subset".to_string(),
                ));
            }
            for st in &clauses[0].body {
                self.lower_stmt(st, env, w, info, dual)?;
            }
            return Ok(());
        }
        let atoms = info.atom_codes.clone();
        let v = self.lower_expr(stmt, env, w, Some(&atoms), None)?;
        if matches!(stmt, Node::Call { .. }) {
            w.w(&format!("{};", v.code.as_str()));
        }
        Ok(())
    }

    /// G7 item B: an mb-client returns MbRet { v, mb } (the received
    /// i64 value plus the updated caller mailbox), so every return in
    /// such a function wraps its i64 value code. Other functions
    /// return the code unchanged. The mailbox parameter is named
    /// "mb_caller" in every mb-client (scalar and actor_client).
    pub(crate) fn mb_ret_wrap(&self, info: &FnInfo, code: &str) -> String {
        if self.mb_clients.contains(&info.key) {
            format!("MbRet {{ v: {}, mb: mb_caller }}", code)
        } else {
            code.to_string()
        }
    }

    pub(crate) fn lower_return(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        if let Node::Case { .. } = node {
            self.lower_case_return(node, env, w, info, dual)?;
            return Ok(());
        }
        if let Node::Match { pat, expr } = node {
            let atoms = info.atom_codes.clone();
            let v = self.lower_expr(expr, env, w, Some(&atoms), None)?;
            self.bind_pattern(pat, &v, env, w, Some(&atoms))?;
            let code = self.ret_code(&v, info)?;
            let code = self.mb_ret_wrap(info, &code);
            w.w(&format!("return {};", code));
            return Ok(());
        }
        let code = self.lower_return_value(node, env, w, info, dual)?;
        let code = self.mb_ret_wrap(info, &code);
        w.w(&format!("return {};", code));
        Ok(())
    }

    pub(crate) fn ret_code(&mut self, v: &Val, info: &FnInfo) -> Result<String, Refusal> {
        let scheme = info.out_scheme.clone().unwrap_or_else(|| "scalar".to_string());
        if matches!(scheme.as_str(), "res" | "tagged" | "plain") {
            return Ok(v.code.as_str().to_string());
        }
        if scheme == "atom" {
            if let Some(Value::Atom(a)) = &v.statik {
                if let Some((_, c)) = info.atom_codes.iter().find(|(n, _)| n == a) {
                    return Ok(c.to_string());
                }
            }
            return Ok(v.code.as_str().to_string());
        }
        if let Some(rt) = &info.ret_type {
            let rt = rt.clone();
            return Ok(self.coerce(v, &rt)?.code.as_str().to_string());
        }
        Ok(v.code.as_str().to_string())
    }

    pub(crate) fn lower_return_value(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        dual: &HashMap<String, String>,
    ) -> Result<String, Refusal> {
        let _ = dual;
        let scheme = info.out_scheme.clone().unwrap_or_else(|| "scalar".to_string());
        let atoms = info.atom_codes.clone();
        if let Node::Tuple(_) = node {
            if matches!(scheme.as_str(), "res" | "tagged" | "plain") {
                return self.build_return_struct(node, env, w, info, Some(&atoms));
            }
            if scheme == "scalar" {
                return Err(Refusal::new(
                    "4012",
                    "tuple return in scalar function".to_string(),
                ));
            }
        }
        if let Node::Atom(a) = node {
            if matches!(scheme.as_str(), "tagged" | "atom") {
                let code = info
                    .atom_codes
                    .iter()
                    .find(|(n, _)| n == a)
                    .map(|(_, c)| *c)
                    .unwrap_or(0);
                if scheme == "tagged" {
                    return Ok(format!(
                        "{} {{ tag: {}, v: 0 }}",
                        info.out_struct.as_ref().unwrap(),
                        code
                    ));
                }
                return Ok(code.to_string());
            }
        }
        let want = self.ret_want(info);
        let mut v = self.lower_expr(node, env, w, Some(&atoms), want.as_ref())?;
        if let Some(rt) = &info.ret_type {
            let rt = rt.clone();
            v = self.coerce(&v, &rt)?;
        }
        Ok(v.code.as_str().to_string())
    }

    pub(crate) fn build_return_struct(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
        atoms: Option<&[(String, i64)]>,
    ) -> Result<String, Refusal> {
        let scheme = info.out_scheme.clone().unwrap_or_default();
        let items = match node {
            Node::Tuple(items) => items,
            _ => unreachable!(),
        };
        if scheme == "res" {
            let first = &items[0];
            if !matches!(first, Node::Atom(_)) {
                return Err(Refusal::new(
                    "4012",
                    "Res result must start with ok/error".to_string(),
                ));
            }
            let first_name = match first {
                Node::Atom(a) => a.clone(),
                _ => unreachable!(),
            };
            if first_name == "ok" {
                let mut vv = self.lower_expr(&items[1], env, w, atoms, None)?;
                vv = self.coerce(&vv, &Ty::I64)?;
                return Ok(format!("Res {{ ok: true, v: {}, err: 0 }}", vv.code.as_str()));
            }
            if first_name == "error" {
                let r = &items[1];
                if let Node::Atom(reason) = r {
                    let code = self.res_err_code(reason);
                    return Ok(format!(
                        "Res {{ ok: false, v: 0, err: {} }}",
                        code
                    ));
                }
                return Err(Refusal::new(
                    "4012",
                    "error reason must be an atom".to_string(),
                ));
            }
            return Err(Refusal::new("4012", "bad Res first atom".to_string()));
        }
        if scheme == "tagged" {
            let first = &items[0];
            if !matches!(first, Node::Atom(_)) {
                return Err(Refusal::new(
                    "4012",
                    "tagged result must start with an atom".to_string(),
                ));
            }
            let first_name = match first {
                Node::Atom(a) => a.clone(),
                _ => unreachable!(),
            };
            let code = info
                .atom_codes
                .iter()
                .find(|(n, _)| n == &first_name)
                .map(|(_, c)| *c)
                .unwrap_or(0);
            let mut vv = self.lower_expr(&items[1], env, w, atoms, None)?;
            vv = self.coerce(&vv, &Ty::I64)?;
            return Ok(format!(
                "{} {{ tag: {}, v: {} }}",
                info.out_struct.as_ref().unwrap(),
                code,
                vv.code.as_str()
            ));
        }
        if scheme == "plain" {
            let fields = self.struct_fields(info.out_struct.as_ref().unwrap())?;
            let mut parts: Vec<String> = Vec::new();
            for (i, (fname, ftype)) in fields.iter().enumerate() {
                let mut vv = self.lower_expr(&items[i], env, w, atoms, None)?;
                vv = self.coerce(&vv, ftype)?;
                parts.push(format!("{}: {}", fname, vv.code.as_str()));
            }
            return Ok(format!(
                "{} {{ {} }}",
                info.out_struct.as_ref().unwrap(),
                parts.join(", ")
            ));
        }
        Err(Refusal::new(
            "4012",
            "bad return struct scheme".to_string(),
        ))
    }
}
