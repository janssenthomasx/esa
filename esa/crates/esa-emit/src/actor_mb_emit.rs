//! G5 mailbox emission: round functions, mb sends/replies, main-side
//! receive scans, and the mailbox helper functions (see actor_mb.rs
//! for the analysis pass and the subset rules).
use crate::actor_mb::contains_call;
use crate::expr::VEnv;
use crate::{ node_children, Translator, Writer };
use esa_ast::{ Code, FnKey, Node, Refusal, Ty, Val, Value };
use std::collections::{ HashMap, HashSet };

impl Translator {
    /// Emit the mailbox structs + helper functions (only when the
    /// module uses mailbox features). Must match sim/actor_sim.sla.
    pub fn emit_mb_helpers(&self, out: &mut Writer) {
        out.w("// G5 mailbox (SEQ-SIM-MB): selective receive + link/monitor + trap_exit.");
        out.w("// Messages are tag + 4 i64 slots. Diagnostic 3001.");
        out.w("");
        out.open("struct MbMsg");
        out.w("tag: i64,");
        out.w("v0: i64,");
        out.w("v1: i64,");
        out.w("v2: i64,");
        out.w("v3: i64,");
        out.close_nosemi();
        out.w("");
        out.open("struct SimMailbox");
        out.w("q: [MbMsg; 16],");
        out.w("head: i64,");
        out.w("tail: i64,");
        // G6 logical clock: ticks counts round invocations for this
        // server; wait_until is 0 (not waiting), a deadline tick, or
        // -1 (after infinity: wait forever).
        out.w("ticks: i64,");
        out.w("wait_until: i64,");
        out.close_nosemi();
        out.w("");
        out.open("struct RoundOut");
        out.w("mb: SimMailbox,");
        out.w("caller: SimMailbox,");
        out.w("exited: bool,");
        out.w("reason: i64,");
        out.close_nosemi();
        out.w("");
        // G7 item B: an mb-client returns MbRet { v, mb } — the
        // received i64 value plus the updated caller mailbox
        // (SimMailbox is passed by value, so the removal inside the
        // client must be carried back in the return value; the caller
        // writes .mb back into its own mailbox variable).
        out.open("struct MbRet");
        out.w("v: i64,");
        out.w("mb: SimMailbox,");
        out.close_nosemi();
        out.w("");
        out.open("fn sim_mailbox_new() -> SimMailbox");
        let zero = "MbMsg { tag: 0, v0: 0, v1: 0, v2: 0, v3: 0 }";
        let qs: Vec<&str> = (0..16).map(|_| zero).collect();
        out.w(&format!(
            "return SimMailbox {{ q: [{}], head: 0, tail: 0, ticks: 0, wait_until: 0 }};",
            qs.join(", ")
        ));
        out.close_nosemi();
        out.w("");
        out.open(
            "fn sim_send(mb: SimMailbox, tag: i64, v0: i64, v1: i64, v2: i64, v3: i64) -> SimMailbox",
        );
        out.w(&format!(
            "if mb.tail >= {} {{ panic({}); }};",
            crate::actor_mb::MB_CAP,
            crate::actor_mb::SIM_PANIC
        ));
        out.w("mb.q[mb.tail] = MbMsg { tag: tag, v0: v0, v1: v1, v2: v2, v3: v3 };");
        out.w("mb.tail = mb.tail + 1;");
        out.w("return mb;");
        out.close_nosemi();
        out.w("");
        out.open("fn sim_remove(mb: SimMailbox, idx: i64) -> SimMailbox");
        out.w("let j = idx;");
        out.open("while j + 1 < mb.tail");
        out.w("mb.q[j] = mb.q[j + 1];");
        out.w("j = j + 1;");
        out.close_nosemi();
        out.w("mb.tail = mb.tail - 1;");
        out.w("return mb;");
        out.close_nosemi();
        out.w("");
    }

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

    /// G12 (L12, muse #26741 ruling A): in a mailbox module, a send
    /// from main/0 to a known non-mailbox server that carries self()
    /// — followed by a receive in main — can never be answered: the
    /// G3 server's reply does not enter mb_main, so the receive
    /// waits forever and the program panics 3001 at runtime. Refuse
    /// 3002 at translation time instead. Fire-and-forget sends (no
    /// self() in the message, or no later receive in main) are not
    /// blocked. B (interop) was deferred by the ruling; C (keep the
    /// panic) was rejected. Called from collect_mb once mb_servers
    /// is built; this file has room under the 700-line cap.
    pub fn check_mb_g3_sends(&self) -> Result<(), Refusal> {
        if self.mb_servers.is_empty() {
            return Ok(());
        }
        let Some(main_clauses) =
            self.module.get_func(&("main".to_string(), 0)).cloned()
        else {
            return Ok(());
        };
        let body = &main_clauses[0].body;
        // Sends per statement (explicit stack walk; a send may sit
        // inside a case branch of a main statement).
        let mut sends: Vec<(usize, Node, Node)> = Vec::new();
        for (i, stmt) in body.iter().enumerate() {
            let mut stack = vec![stmt.clone()];
            while let Some(n) = stack.pop() {
                if let Node::Send { to, msg } = &n {
                    sends.push((i, (**to).clone(), (**msg).clone()));
                }
                stack.extend(node_children(&n));
            }
        }
        for (i, to, msg) in &sends {
            let Node::Var(v) = to else { continue };
            let Some((_, (srv, cargs))) =
                self.spawn_map.iter().find(|(n, _)| n == v)
            else {
                continue;
            };
            let key = (srv.clone(), cargs.len());
            if self.mb_servers.contains(&key) {
                continue;
            }
            if !contains_call(msg, "self") {
                continue;
            }
            let mut later_recv = false;
            for stmt in &body[i + 1..] {
                let mut stack = vec![stmt.clone()];
                while let Some(n) = stack.pop() {
                    if matches!(n, Node::Receive { .. }) {
                        later_recv = true;
                        break;
                    }
                    stack.extend(node_children(&n));
                }
                if later_recv {
                    break;
                }
            }
            if later_recv {
                return Err(Refusal::new(
                    "3002",
                    "send from mailbox context to non-mailbox server with a reply awaited in main (L12)".to_string(),
                ));
            }
        }
        Ok(())
    }

    /// Lower a send to an mb-server from main/0: enqueue + run one
    /// round + exit propagation for main's links/monitors.
    pub fn lower_mb_send(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
        pidvar: &str,
        srv_key: &FnKey,
    ) -> Result<Val, Refusal> {
        if !self.mb_in_main {
            return Err(Refusal::new(
                "3003",
                "send to mailbox server only in main/0".to_string(),
            ));
        }
        let msg = match node {
            Node::Send { msg, .. } => (**msg).clone(),
            _ => unreachable!(),
        };
        let (tag, slots) = self.lower_message(&msg, env, w, "0")?;
        let mbvar = format!("mb_{}", pidvar);
        let pidcode = self.pid_code(pidvar).unwrap_or(0);
        let srv = &srv_key.0;
        w.w(&format!(
            "// SEQ-SIM-MB: {} ! msg -> enqueue + {}_round() (diagnostic 3001)",
            pidvar, srv
        ));
        w.w(&format!(
            "{} = sim_send({}, {}, {}, {}, {}, {});",
            mbvar, mbvar, tag, slots[0], slots[1], slots[2], slots[3]
        ));
        let r = self.tmp();
        w.w(&format!(
            "let {} = {}_round({}, mb_main, {});",
            r, srv, mbvar, pidcode
        ));
        w.w(&format!("{} = {}.mb;", mbvar, r));
        w.w(&format!("mb_main = {}.caller;", r));
        // G7 item A: the server may have ended in this round; the
        // main-side wait loop only drives servers still alive.
        w.w(&format!(
            "if {}.exited {{ alive_{} = false; }};",
            r, pidvar
        ));
        self.emit_mb_exit_propagation(&r, pidvar, w);
        Ok(Val::new(
            Code::Str("0".to_string()),
            Ty::I64,
            Some(Value::Int(0)),
        ))
    }

    /// Lower a reply send inside a round body (`From ! Msg` where
    /// From was bound by the receive pattern): enqueue into the
    /// caller mailbox. No round call: the caller is main/0.
    pub fn lower_mb_reply(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let msg = match node {
            Node::Send { msg, .. } => (**msg).clone(),
            _ => unreachable!(),
        };
        let (tag, slots) = self.lower_message(&msg, env, w, "self_pid")?;
        w.w("// SEQ-SIM-MB: reply to caller (diagnostic 3001)");
        w.w(&format!(
            "caller = sim_send(caller, {}, {}, {}, {}, {});",
            tag, slots[0], slots[1], slots[2], slots[3]
        ));
        Ok(Val::new(
            Code::Str("0".to_string()),
            Ty::I64,
            Some(Value::Int(0)),
        ))
    }

    /// Lower a send to self() (G7 item A): enqueue into the sender's
    /// own mailbox without running a round. The message is received
    /// on the next round (server) or the next receive (main), like
    /// Erlang — this is what lets a server reply "late", one round
    /// after the message that triggered it. In a round the mailbox
    /// is `mb`; in main/0 it is `mb_main`. Anywhere else (non-mb
    /// module, scalar function) refuse 3002 as before.
    pub fn lower_mb_self_send(
        &mut self,
        node: &Node,
        env: &mut VEnv,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        if !self.mb_uses {
            return Err(Refusal::new(
                "3002",
                "send to unknown pid".to_string(),
            ));
        }
        // G7 item B: in an mb-client function the sender's mailbox
        // is the caller's mb (mb_caller_var); in a round it is `mb`,
        // in main/0 it is `mb_main`.
        let (mbvar, self_pid) = if self.mb_in_round {
            ("mb".to_string(), "self_pid".to_string())
        } else if self.mb_in_main {
            ("mb_main".to_string(), "0".to_string())
        } else if let Some(v) = &self.mb_caller_var {
            (v.clone(), "0".to_string())
        } else {
            return Err(Refusal::new(
                "3002",
                "send to unknown pid".to_string(),
            ));
        };
        let msg = match node {
            Node::Send { msg, .. } => (**msg).clone(),
            _ => unreachable!(),
        };
        let (tag, slots) = self.lower_message(&msg, env, w, &self_pid)?;
        w.w("// SEQ-SIM-MB: self() ! msg -> enqueue into own mailbox, no round (diagnostic 3001)");
        w.w(&format!(
            "{} = sim_send({}, {}, {}, {}, {}, {});",
            mbvar, mbvar, tag, slots[0], slots[1], slots[2], slots[3]
        ));
        Ok(Val::new(
            Code::Str("0".to_string()),
            Ty::I64,
            Some(Value::Int(0)),
        ))
    }


}

impl Translator {
    /// Lower a link-family call in main/0 (link/unlink/monitor/
    /// demonitor/process_flag). Only reachable from main/0
    /// straight-line code (collect_mb refuses all other placements);
    /// lower_tests re-lowers the same statements, so the operation
    /// is an exact replay: link is idempotent, monitor replays the
    /// same ref id, demonitor/process_flag replay their state.
    pub fn lower_link_family(
        &mut self,
        name: &str,
        args: &[Node],
        env: &mut VEnv,
        w: &mut Writer,
    ) -> Result<Val, Refusal> {
        let zero = || {
            Val::new(
                Code::Str("0".to_string()),
                Ty::I64,
                Some(Value::Int(0)),
            )
        };
        // A link-family call outside main/0 lowering (the @test
        // replay runs with mb_in_main set, see lower_tests) is
        // refused by collect_mb already; here we only handle the
        // main/0 pass and its exact replay.
        match name {
            "link" | "unlink" => {
                let target = match &args[0] {
                    Node::Var(v) => v.clone(),
                    _ => {
                        return Err(Refusal::new(
                            "3004",
                            format!("{}/1 target must be a pid variable", name),
                        ));
                    }
                };
                if name == "link" {
                    if !self.mb_links.contains(&target) {
                        self.mb_links.push(target);
                    }
                } else if let Some(pos) =
                    self.mb_links.iter().position(|t| t == &target)
                {
                    self.mb_links.remove(pos);
                }
                let _ = (env, w);
                Ok(zero())
            }
            "monitor" => {
                let target = match &args[1] {
                    Node::Var(v) => v.clone(),
                    _ => {
                        return Err(Refusal::new(
                            "3004",
                            "monitor/2 target must be a pid variable".to_string(),
                        ));
                    }
                };
                // Always a fresh ref id. The @test replay re-lowers
                // main after reset_mb_main_state, so it assigns the
                // same ids in the same order (exact replay).
                let id = self.mb_mon_next;
                self.mb_mon_next += 1;
                self.mb_mons.push((target, "process".to_string(), id));
                Ok(Val::new(
                    Code::Str(id.to_string()),
                    Ty::I64,
                    Some(Value::Int(id)),
                ))
            }
            "demonitor" => {
                let r = self.lower_expr(&args[0], env, w, None, None)?;
                let id = match r.statik {
                    Some(Value::Int(id)) => id,
                    _ => {
                        return Err(Refusal::new(
                            "3004",
                            "demonitor ref must be a monitor/2 result".to_string(),
                        ));
                    }
                };
                if let Some(pos) = self.mb_mons.iter().position(|(_, _, i)| *i == id) {
                    self.mb_mons.remove(pos);
                } else {
                    return Err(Refusal::new(
                        "3004",
                        "demonitor of a ref this module never monitored"
                            .to_string(),
                    ));
                }
                Ok(zero())
            }
            "process_flag" => {
                let old = self.mb_trap;
                if let Node::Atom(flag) = &args[0] {
                    if flag != "trap_exit" {
                        return Err(Refusal::new(
                            "3004",
                            "only process_flag(trap_exit, Bool) supported".to_string(),
                        ));
                    }
                } else {
                    return Err(Refusal::new(
                        "3004",
                        "only process_flag(trap_exit, Bool) supported".to_string(),
                    ));
                }
                match &args[1] {
                    Node::Atom(b) if b == "true" => self.mb_trap = true,
                    Node::Atom(b) if b == "false" => self.mb_trap = false,
                    _ => {
                        return Err(Refusal::new(
                            "3004",
                            "process_flag(trap_exit, Bool) needs a boolean literal"
                                .to_string(),
                        ));
                    }
                }
                Ok(Val::new(
                    Code::Str(if old { "true" } else { "false" }.to_string()),
                    Ty::Bool,
                    Some(Value::Atom(if old {
                        "true".to_string()
                    } else {
                        "false".to_string()
                    })),
                ))
            }
            _ => unreachable!(),
        }
    }
}
