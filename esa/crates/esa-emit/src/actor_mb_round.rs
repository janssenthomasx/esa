//! Mailbox round emission (split out of actor_mb_emit.rs,
//! G13): lower_mb_round + emit_round_after_body — the server
//! round function and its after body. The helpers, sends,
//! replies, link family and the L12 interop check stay in
//! actor_mb_emit.rs.

use crate::expr::VEnv;
use crate::{ Translator, Writer };
use esa_ast::{ Code, FnKey, Node, Refusal, Ty, Val };
use std::collections::{ HashMap, HashSet };

impl Translator {
    /// Lower an mb-server function to `<srv>_round(mb_in, caller_in,
    /// self_pid) -> RoundOut`. The server body must be exactly one
    /// receive (single fn clause); anything else is refused.
    pub fn lower_mb_round(
        &mut self,
        key: &FnKey,
        info: &esa_ast::FnInfo,
        out: &mut Writer,
    ) -> Result<(), Refusal> {
        let clauses = self.module.get_func(key).unwrap().clone();
        if clauses.len() != 1 {
            return Err(Refusal::new(
                "3002",
                "actor server with multiple clauses not supported".to_string(),
            ));
        }
        let mut recvs: Vec<(Vec<esa_ast::CaseClause>, Option<Box<esa_ast::ReceiveAfter>>)> =
            Vec::new();
        for e in &clauses[0].body {
            if let Node::Receive { clauses: rcs, after } = e {
                recvs.push((rcs.clone(), after.clone()));
            } else {
                return Err(Refusal::new(
                    "3002",
                    "actor server body must be a single receive".to_string(),
                ));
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
        let (rcs, after) = &recvs[0];
        let (after_kind, after_body) = self.validate_after(after)?;
        // Validate every clause pattern up front (so a bad pattern
        // fails before any code is emitted).
        let iq = self.tmp();
        let mq = self.tmp();
        let empty_env: VEnv = HashMap::new();
        let mut clause_plans: Vec<(String, Vec<(String, String)>, (bool, i64), HashSet<String>)> =
            Vec::new();
        for cl in rcs {
            let (cond, binds) =
                self.recv_clause_match(&cl.pat, cl.guard.as_deref(), &mq, &empty_env)?;
            let (exited, reason) = self.clause_exit_status(&cl.body, &key.0)?;
            let reply_vars = self.collect_reply_vars(&cl.body);
            clause_plans.push((cond, binds, (exited, reason), reply_vars));
        }
        let (after_exited, after_reason) = match after_kind {
            crate::actor_mb::AfterKind::None => (false, 0),
            _ => self.clause_exit_status(&after_body, &key.0)?,
        };
        out.open(&format!(
            "fn {}_round(mb_in: SimMailbox, caller_in: SimMailbox, self_pid: i64) -> RoundOut",
            key.0
        ));
        out.w("let mb = mb_in;");
        out.w("let caller = caller_in;");
        // G6: one logical-clock tick per round invocation (only for
        // servers whose receive can wait: after N / after infinity).
        let waits = matches!(
            after_kind,
            crate::actor_mb::AfterKind::Ms(_) | crate::actor_mb::AfterKind::Infinity
        );
        if waits {
            out.w("mb.ticks = mb.ticks + 1;");
        }
        out.w(&format!("let {} = mb.head;", iq));
        out.open(&format!("while {} < mb.tail", iq));
        out.w(&format!("let {} = mb.q[{}];", mq, iq));
        for (ci, cl) in rcs.iter().enumerate() {
            let (cond, binds, (exited, reason), reply_vars) = &clause_plans[ci];
            out.open(&format!("if {}", cond));
            out.w(&format!("mb = sim_remove(mb, {});", iq));
            if waits {
                // G6: a match ends any pending wait.
                out.w("mb.wait_until = 0;");
            }
            let mut cenv: VEnv = HashMap::new();
            for (v, code) in binds {
                cenv.insert(
                    v.clone(),
                    Val::new(Code::Str(code.clone()), Ty::I64, None),
                );
            }
            self.mb_reply_vars = reply_vars.clone();
            self.mb_in_round = true;
            for stmt in &cl.body {
                if let Node::Call { module, name, .. } = stmt {
                    if module.is_none() && name == &key.0 {
                        continue;
                    }
                    if module.is_none() && name == "exit" {
                        continue;
                    }
                }
                self.lower_stmt(stmt, &mut cenv, out, info, &HashMap::new())?;
            }
            self.mb_in_round = false;
            self.mb_reply_vars.clear();
            out.w(&format!(
                "return RoundOut {{ mb: mb, caller: caller, exited: {}, reason: {} }};",
                exited, reason
            ));
            out.close();
        }
        out.w(&format!("{} = {} + 1;", iq, iq));
        out.close_nosemi();
        match after_kind {
            crate::actor_mb::AfterKind::None => {}
            crate::actor_mb::AfterKind::Zero => {
                out.w("// SEQ-SIM-MB: no message matched; after 0 body runs (diagnostic 3001)");
                self.emit_round_after_body(
                    &after_body,
                    key,
                    info,
                    out,
                    after_exited,
                    after_reason,
                )?;
            }
            crate::actor_mb::AfterKind::Ms(n) => {
                // G6: after N waits N logical ticks (one tick per
                // round invocation); a match during the wait wins, the
                // after body only runs once the deadline is reached.
                out.w("// SEQ-SIM-MB: after N waits N logical ticks; a match during the wait wins (diagnostic 3001)");
                out.w("if mb.wait_until == 0 {");
                out.w(&format!("mb.wait_until = mb.ticks + {};", n));
                out.w("};");
                out.open("if mb.ticks >= mb.wait_until");
                out.w("mb.wait_until = 0;");
                self.emit_round_after_body(
                    &after_body,
                    key,
                    info,
                    out,
                    after_exited,
                    after_reason,
                )?;
                out.close();
            }
            crate::actor_mb::AfterKind::Infinity => {
                // G6: after infinity waits until a matching message
                // arrives; it never runs the after body and never
                // panics (a real process would block forever).
                out.w("// SEQ-SIM-MB: after infinity waits until a matching message arrives (diagnostic 3001)");
                out.w("if mb.wait_until == 0 {");
                out.w("mb.wait_until = -1;");
                out.w("};");
            }
        }
        out.w("return RoundOut { mb: mb, caller: caller, exited: false, reason: 0 };");
        out.close_nosemi();
        out.w("");
        Ok(())
    }

    /// Lower an `after` body inside a round (self-calls and exit/1
    /// are skipped here; the exit status was computed up front), then
    /// return the round's exit status.
    fn emit_round_after_body(
        &mut self,
        after_body: &[Node],
        key: &FnKey,
        info: &esa_ast::FnInfo,
        out: &mut Writer,
        after_exited: bool,
        after_reason: i64,
    ) -> Result<(), Refusal> {
        self.mb_in_round = true;
        let mut aenv: VEnv = HashMap::new();
        for stmt in after_body {
            if let Node::Call { module, name, .. } = stmt {
                if module.is_none() && name == &key.0 {
                    continue;
                }
                if module.is_none() && name == "exit" {
                    continue;
                }
            }
            self.lower_stmt(stmt, &mut aenv, out, info, &HashMap::new())?;
        }
        self.mb_in_round = false;
        out.w(&format!(
            "return RoundOut {{ mb: mb, caller: caller, exited: {}, reason: {} }};",
            after_exited, after_reason
        ));
        Ok(())
    }

    /// Spawned mailbox servers in main/0, in spawn order: (pid var,
    /// server fn name, pid code). Used by the G7 main-side wait loop
    /// to drive one round per server per tick.
    pub(crate) fn mb_server_list(&self) -> Vec<(String, String, i64)> {
        let mut out = Vec::new();
        for (pv, (srv, cargs)) in &self.spawn_map {
            let key = (srv.clone(), cargs.len());
            if self.is_mb_server(&key) {
                out.push((pv.clone(), srv.clone(), self.pid_code(pv).unwrap_or(0)));
            }
        }
        out
    }

    /// Emit the exit propagation for one round result `r` (a RoundOut
    /// temp) of the server spawned as `pidvar`: an EXIT message to
    /// main's mailbox for a trapping link, a loud panic for a
    /// non-trapping abnormal exit, DOWN messages to monitors. The
    /// emitted text is identical at every call site (lower_mb_send
    /// and the G7 main-side wait loop), so it lives here once. G7
    /// item C will change the non-trapping abnormal branch here.
    pub(crate) fn emit_mb_exit_propagation(
        &mut self,
        r: &str,
        pidvar: &str,
        w: &mut Writer,
    ) {
        let pidcode = self.pid_code(pidvar).unwrap_or(0);
        let linked = self.mb_links.iter().any(|t| t == pidvar);
        let mons: Vec<(i64, String)> = self
            .mb_mons
            .iter()
            .filter(|(t, _, _)| t == pidvar)
            .map(|(t, _, id)| (*id, t.clone()))
            .collect();
        if linked || !mons.is_empty() {
            w.open(&format!("if {}.exited", r));
            if linked {
                if self.mb_trap {
                    let exit_tag = self.atom_code_global("EXIT");
                    w.w(&format!(
                        "mb_main = sim_send(mb_main, {}, {}, {}.reason, 0, 0);",
                        exit_tag, pidcode, r
                    ));
                } else {
                    // G7 item C: a non-trapping link whose worker dies
                    // abnormally kills main with the same reason: print
                    // the reason code (sim's own format, ruling A) and
                    // end main at once (exe rc=0, runner requirement).
                    let normal = self.atom_code_global("normal");
                    w.open(&format!("if {}.reason != {}", r, normal));
                    w.w(&format!("println(\"killed: {{}}\", {}.reason);", r));
                    w.w("return 0;");
                    w.close();
                }
            }
            for (refid, _) in &mons {
                let down_tag = self.atom_code_global("DOWN");
                let proc_code = self.atom_code_global("process");
                w.w(&format!(
                    "mb_main = sim_send(mb_main, {}, {}, {}, {}, {}.reason);",
                    down_tag, refid, proc_code, pidcode, r
                ));
            }
            w.close();
        }
    }

}
