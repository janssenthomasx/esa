//! Actor function lowering (mirrors Python
//! _lower_actor_server_fn/_lower_actor_client_fn).
use crate::expr::VEnv;
use crate::{ node_children, Translator, Writer };
use esa_ast::{ FnInfo, FnKey, Node, Refusal, Ty };
use esa_ast::ty::{ sla_type };
use std::collections::{ HashMap, HashSet };

impl Translator {
    pub(crate) fn lower_actor_server_fn(
        &mut self,
        key: &FnKey,
        info: &FnInfo,
        out: &mut Writer,
    ) -> Result<(), Refusal> {
        // G5: mailbox servers lower to <srv>_round(mb_in, caller_in,
        // self_pid) -> RoundOut instead of the G3 () -> i64 round.
        if self.is_mb_server(key) {
            return self.lower_mb_round(key, info, out);
        }
        let clauses = self.module.get_func(key).unwrap().clone();
        // G3: a server must have exactly one receive with exactly one
        // clause. Taking rcs[0] silently dropped further clauses
        // (r_recv2 probe: two-clause receive generated a round that
        // only handled the first clause). Refuse loudly instead.
        let mut recvs: Vec<&Vec<esa_ast::CaseClause>> = Vec::new();
        for cl in &clauses {
            for e in &cl.body {
                if let Node::Receive { clauses: rcs, .. } = e {
                    recvs.push(rcs);
                }
            }
        }
        if recvs.is_empty() {
            return Err(Refusal::new(
                "3002",
                "actor server without receive".to_string(),
            ));
        }
        if recvs.len() > 1 {
            return Err(Refusal::new(
                "3002",
                "multiple receives in actor server".to_string(),
            ));
        }
        let rcs = recvs[0];
        if rcs.len() != 1 {
            return Err(Refusal::new(
                "3002",
                "multi-clause receive outside sim subset".to_string(),
            ));
        }
        let recv_body = rcs[0].body.clone();
        let recv_pat = Some(rcs[0].pat.clone());
        out.open(&format!("fn {}_round() -> i64", key.0));
        let mut env: VEnv = HashMap::new();
        if let Some(pat) = &recv_pat {
            self.bind_pattern_vars(pat, &mut env);
        }
        for stmt in &recv_body {
            if matches!(stmt, Node::Send { .. }) {
                continue;
            }
            if let Node::Call { module, name, .. } = stmt {
                if module.is_none() && name == &key.0 {
                    continue;
                }
            }
            self.lower_stmt(stmt, &mut env, out, info, &HashMap::new())?;
        }
        out.w("return 0;");
        out.close_nosemi();
        out.w("");
        Ok(())
    }

    pub(crate) fn lower_actor_client_fn(
        &mut self,
        key: &FnKey,
        info: &FnInfo,
        out: &mut Writer,
    ) -> Result<(), Refusal> {
        let clauses = self.module.get_func(key).unwrap().clone();
        let names = self.sla_param_names(key, info);
        let mut pid_idx: HashSet<usize> = HashSet::new();
        for cl in &clauses {
            for e in &cl.body {
                self.collect_send_targets(e, &mut pid_idx, &cl.args);
            }
        }
        let mut params: Vec<String> = Vec::new();
        for (j, nm) in names.iter().enumerate() {
            if pid_idx.contains(&j) {
                continue;
            }
            if info.is_tri(j) || info.is_bl(j) || info.is_int_param(j).is_some() {
                // G25: a BL param cannot travel as an actor-client
                // argument (the client signature has no four-slot
                // form) — refuse loudly instead of emitting a
                // mismatched single Bytes parameter.
                if info.is_bl(j) && !info.is_tri(j) {
                    return Err(Refusal::new(
                        "4011",
                        "binary/list param in actor function not supported"
                            .to_string(),
                    ));
                }
                // G9 (L8): dual parameter as a triple (flag, int
                // slot, float slot) — same as sla_params. G24: kind
                // B names its flag isfa_<nm> ("is float"). G25:
                // kind T names its flag istr_<nm> ("is int").
                let flag = if info.is_tri(j) {
                    format!("istr_{}: bool", nm)
                } else if info.dual_kind(j) == Some("B") {
                    format!("isfa_{}: bool", nm)
                } else {
                    format!("is_{}: bool", nm)
                };
                params.push(flag);
                params.push(format!("{}_i: i64", nm));
                params.push(format!("{}_f: f64", nm));
                continue;
            }
            let t = info.param_types.get(j).cloned().unwrap_or(Ty::I64);
            params.push(format!("{}: {}", nm, sla_type(&t)?));
        }
        // G7 item B: an mb-client takes the caller's mailbox as an
        // extra trailing parameter (mb_caller_var is set by lower_fn).
        if self.mb_clients.contains(key) {
            params.push("mb_caller: SimMailbox".to_string());
        }
        // G7 item B: an mb-client returns MbRet { v, mb } (the
        // received value plus the updated caller mailbox), not the
        // plain i64 the Erlang trace reports.
        let ret = if self.mb_clients.contains(key) {
            "MbRet"
        } else {
            "i64"
        };
        out.open(&format!("fn {}({}) -> {}", key.0, params.join(", "), ret));
        for (ci, cl) in clauses.iter().enumerate() {
            let (mut env, dual, tails) = self.scalar_clause_env(key, info, cl, &names)?;
            for j in &pid_idx {
                if let Node::Var(v) = &cl.args[*j] {
                    env.remove(v);
                }
            }
            let conds = self.scalar_clause_conds(key, info, cl, &mut env, &dual, &names)?;
            let is_last = ci == clauses.len() - 1;
            if conds.is_empty() && is_last {
                self.emit_tail_copies(&tails, &mut env, out);
                self.lower_actor_client_body(&cl.body, &mut env, out, info)?;
            } else {
                out.open(&format!(
                    "if {}",
                    if conds.is_empty() {
                        "true".to_string()
                    } else {
                        conds.join(" && ")
                    }
                ));
                self.emit_tail_copies(&tails, &mut env, out);
                self.lower_actor_client_body(&cl.body, &mut env, out, info)?;
                out.close();
            }
        }
        if !self.clause_is_catchall(&clauses[clauses.len() - 1]) {
            let p = self.panic();
            out.w(&format!("panic({});", p));
            let d = self.default_return_expr(info);
            // G7 item B: the catch-all fallback is a function return,
            // so an mb-client wraps it in MbRet.
            let d = self.mb_ret_wrap(info, &d);
            out.w(&format!("return {};", d));
        }
        out.close_nosemi();
        out.w("");
        Ok(())
    }

    pub(crate) fn collect_send_targets(
        &self,
        node: &Node,
        pid_idx: &mut HashSet<usize>,
        args: &[Node],
    ) {
        if let Node::Send { to, .. } = node {
            if let Node::Var(v) = &**to {
                for (j, p) in args.iter().enumerate() {
                    if let Node::Var(pv) = p {
                        if pv == v {
                            pid_idx.insert(j);
                        }
                    }
                }
            }
        }
        for child in node_children(node) {
            self.collect_send_targets(&child, pid_idx, args);
        }
    }

    pub(crate) fn lower_actor_client_body(
        &mut self,
        body: &[Node],
        env: &mut VEnv,
        w: &mut Writer,
        info: &FnInfo,
    ) -> Result<(), Refusal> {
        for stmt in &body[..body.len() - 1] {
            self.lower_stmt(stmt, env, w, info, &HashMap::new())?;
        }
        let last = &body[body.len() - 1];
        if let Node::Atom(a) = last {
            if a == "ok" {
                // G7 item B: an mb-client wraps its return in MbRet.
                let code = self.mb_ret_wrap(info, "0");
                w.w(&format!("return {};", code));
                return Ok(());
            }
        }
        if let Node::Call { module, name, args } = last {
            if module.is_none() && self.has_fn(&(name.clone(), args.len())) {
                let atoms = info.atom_codes.clone();
                let v = self.lower_expr(last, env, w, Some(&atoms), None)?;
                // G7 item B: an mb-client wraps its return in MbRet.
                let code = self.mb_ret_wrap(info, v.code.as_str());
                w.w(&format!("return {};", code));
                return Ok(());
            }
        }
        self.lower_return(last, env, w, info, &HashMap::new())
    }

}
