//! G5 mailbox lowering: selective receive, link/monitor, trap_exit.
//!
//! Sequential-simulation model (SEQ-SIM-MB, diagnostic 3001). A server
//! is a *mailbox server* (mb-server) when its receive uses any G5
//! feature: multi-clause receive, `after`, `exit/1` in its body, or
//! being a link/monitor target. Old-style servers (single clause, no
//! after, no exit, never linked/monitored) keep the G3 direct-round
//! lowering byte-identical.
//!
//! Messages are `MbMsg { tag, v0, v1, v2, v3 }`: the tag is a global
//! atom code, the slots are i64 payload values. `send` to an
//! mb-server enqueues into the target mailbox and immediately runs
//! one round; the round scans the mailbox head-to-tail, tries each
//! clause in order (pattern + guard), executes the first hit and
//! removes that message, and falls through to the `after` body (or
//! returns with nothing consumed) when nothing matches. Replies go
//! to the caller mailbox. A round reports `RoundOut { mb, caller,
//! exited, reason }`; the driver (main/0) performs exit propagation
//! (EXIT to trapping links, DOWN to monitors) right after the call.
//!
//! Subset limits (loud refusals, never silent wrong code):
//! - messages: atom or `{Tag, V...}` with at most 4 i64 payloads
//!   (int / int var / pid var / self()); atom payloads, nested
//!   tuples, floats, bare variables are refused 3003.
//! - receive patterns: atom / int literal / `{Tag, ...}` tuple with
//!   literal, unbound-var or bound-var elements; `_` matches
//!   anything; bare variable patterns, list/binary/nested patterns
//!   are refused 3003.
//! - link/monitor/process_flag only in main/0 straight-line code.
//! - mb-server sends/receives only in main/0 (client functions are
//!   refused 3003); a server body must be a single receive.
//! - `after` timeouts: int literal >= 0 or the `infinity` atom;
//!   anything else is refused 3003. In the sequential sim a server
//!   receive with `after N` (N > 0) waits N logical ticks (one tick
//!   per round invocation of that server): a message that arrives
//!   during the wait still wins, the after body only runs once the
//!   deadline is reached. `after infinity` waits until a matching
//!   message arrives and never panics. (G6; `after 0` still times
//!   out immediately. A main-side receive still cannot wait for new
//!   arrivals — main is the driver — so main-side `after N` stays
//!   equivalent to `after 0`, and main-side `after infinity` with
//!   no match still reports a loud 3001 deadlock instead of hanging
//!   the test run.)
//! - new codes: 3003 selective-receive sub-form, 3004
//!   link/monitor/trap sub-form. 3002 keeps its old meanings.
use crate::{ node_children, Translator };
use esa_ast::{ FnKey, Node, Refusal };
use std::collections::HashSet;

/// Mailbox queue capacity (messages).
pub const MB_CAP: i64 = 16;
/// Payload slots per message (after the tag).
pub const MB_SLOTS: usize = 4;
/// Panic code for sim limits (mailbox full, after-infinity no-match,
/// receive-without-after no-match in main, non-trapping abnormal
/// exit to main). Also the sim diagnostic code (3001).
pub const SIM_PANIC: i64 = 3001;

/// Bound on a main-side `after infinity` wait (G7 item A): main
/// waits at most this many logical ticks for a matching message,
/// then reports a loud deadlock diagnosis (3001) naming the rounds
/// waited. True Erlang would block forever; the sim bounds the wait
/// so a stuck test terminates. K = 100: far above the 1–2 ticks any
/// constructed case needs for a late reply to arrive (measured in
/// the G7 main-after-wait / main-after-inf cases, where the reply
/// lands on tick 1).
pub const MB_MAIN_INF_WAIT_TICKS: i64 = 100;

/// The `after` tail of a receive, classified by the emitter.
#[derive(Clone, PartialEq)]
pub enum AfterKind {
    None,
    /// `after 0 -> Body`.
    Zero,
    /// `after N -> Body` with a literal N > 0.
    Ms(i64),
    /// `after infinity -> Body`.
    Infinity,
}

impl Translator {
    /// G5 analysis pass (runs in `lower()` after `collect_spawns`).
    /// Computes pid codes, the mb-server set and `mb_uses`; validates
    /// link-family placement. May refuse 3003/3004.
    pub fn collect_mb(&mut self) -> Result<(), Refusal> {
        // Pid codes: main is 0; spawn sites in main count 1, 2, ...
        // in source (walk) order.
        self.pid_codes = self
            .spawn_map
            .iter()
            .enumerate()
            .map(|(i, (v, _))| (v.clone(), i as i64 + 1))
            .collect();
        // Scan main/0 for mb forms and link-family placement.
        let mut linked_targets: HashSet<String> = HashSet::new();
        let mut uses = false;
        if let Some(main_clauses) =
            self.module.get_func(&("main".to_string(), 0)).cloned()
        {
            for stmt in &main_clauses[0].body {
                self.scan_mb_main_stmt(stmt, false, &mut linked_targets, &mut uses)?;
            }
            // G6: a receive-as-value in main/0 (`V = receive ...
            // end`) also uses the mailbox (mb_main must be emitted).
            for stmt in &main_clauses[0].body {
                if let Node::Match { expr, .. } = stmt {
                    if matches!(&**expr, Node::Receive { .. }) {
                        uses = true;
                    }
                }
            }
        }
        // Link-family calls are main-only.
        for (key, _) in self.module.funcs.clone() {
            if key.0 == "main" {
                continue;
            }
            let clauses = match self.module.get_func(&key) {
                Some(c) => c.clone(),
                None => continue,
            };
            for cl in &clauses {
                for e in &cl.body {
                    self.scan_mb_no_link(e)?;
                }
            }
        }
        // mb-server set.
        for (key, _) in self.module.funcs.clone() {
            let info = match self.fns.iter().find(|(k, _)| k == &key) {
                Some((_, i)) => i.clone(),
                None => continue,
            };
            if info.kind != "actor_server" {
                continue;
            }
            let clauses = match self.module.get_func(&key) {
                Some(c) => c.clone(),
                None => continue,
            };
            let mut is_mb = false;
            for cl in &clauses {
                for e in &cl.body {
                    if let Node::Receive { clauses: rcs, after } = e {
                        if rcs.len() > 1 || after.is_some() {
                            is_mb = true;
                        }
                    }
                    if contains_exit_call(e) {
                        is_mb = true;
                    }
                }
            }
            for (pidvar, (srv, cargs)) in &self.spawn_map {
                if *srv == key.0 && cargs.len() == key.1 && linked_targets.contains(pidvar) {
                    is_mb = true;
                }
            }
            if is_mb {
                self.mb_servers.insert(key);
            }
        }
        // mb-servers take no parameters (the round has no place to
        // get them from; the spawn fun passes nothing).
        for key in self.mb_servers.clone() {
            if let Some(clauses) = self.module.get_func(&key) {
                for cl in clauses {
                    for a in &cl.args {
                        match a {
                            Node::Var(v) if v == "_" => {}
                            _ => {
                                return Err(Refusal::new(
                                    "3002",
                                    "actor server with parameters not supported"
                                        .to_string(),
                                ));
                            }
                        }
                    }
                }
            }
        }
        // exit/1 is only allowed in mb-server bodies (validated
        // there by clause_exit_status, 3004 for bad placement). In
        // any other non-main function it must be refused 4009 here:
        // the type tracer cannot infer a return type through exit/1,
        // so without this the fn would fail later with a confusing
        // 4012 "cannot render type Unknown" instead.
        for (key, _) in self.module.funcs.clone() {
            if key.0 == "main" || self.mb_servers.contains(&key) {
                continue;
            }
            if let Some(clauses) = self.module.get_func(&key) {
                for cl in clauses {
                    for e in &cl.body {
                        if contains_exit_call(e) {
                            return Err(Refusal::new(
                                "4009",
                                "exit/1 only in actor server body".to_string(),
                            ));
                        }
                    }
                }
            }
        }
        // G6: a receive-as-value (`V = receive ... end`) in a
        // function that is neither main/0 nor an mb-server is
        // outside the sim subset (the value form is main/0 only; a
        // server body must be a single top-level receive statement).
        // Refuse 3002 here: the type tracer cannot infer a type
        // through receive, so without this the function fails later
        // with a confusing 4012 "cannot render type Unknown"
        // instead (same reason as the exit/1 scan above).
        // Statement-form receives are NOT scanned: in G3 modules
        // lower_stmt inlines a single-clause receive body in client
        // functions (actor_two/actor_msg/b_actor depend on it), and
        // in mb modules lower_stmt refuses them 3003 itself.
        for (key, _) in self.module.funcs.clone() {
            if key.0 == "main" || self.mb_servers.contains(&key) {
                continue;
            }
            if let Some(clauses) = self.module.get_func(&key) {
                for cl in clauses {
                    for e in &cl.body {
                        if contains_recv_value(e) {
                            return Err(Refusal::new(
                                "3002",
                                "receive outside actor lowering".to_string(),
                            ));
                        }
                    }
                }
            }
        }
        self.mb_uses = uses || !self.mb_servers.is_empty();
        // Second pass (only when the module uses mailboxes): a
        // receive or an mb-server send inside a branch (case/try/fun/
        // comp body) would be re-lowered by lower_tests into the
        // @test body, where mb_main / mb_<pid> are not defined. The
        // G5 subset keeps both at main/0 top level (3004).
        if self.mb_uses {
            if let Some(main_clauses) =
                self.module.get_func(&("main".to_string(), 0)).cloned()
            {
                for stmt in &main_clauses[0].body {
                    self.check_mb_branch_placement(stmt, false)?;
                }
            }
        }
        Ok(())
    }

    /// Refuse receives and mb-server sends inside branches of
    /// main/0 (see collect_mb). Receive clause bodies are not
    /// branches for this check: a top-level receive is skipped by
    /// lower_tests, so sends inside its bodies never reach the
    /// @test body.
    fn check_mb_branch_placement(
        &self,
        node: &Node,
        in_branch: bool,
    ) -> Result<(), Refusal> {
        if let Node::Receive { clauses, after } = node {
            if in_branch {
                return Err(Refusal::new(
                    "3004",
                    "receive only in main/0 straight-line code".to_string(),
                ));
            }
            for cl in clauses {
                for e in &cl.body {
                    self.check_mb_branch_placement(e, false)?;
                }
            }
            if let Some(a) = after {
                for e in &a.body {
                    self.check_mb_branch_placement(e, false)?;
                }
            }
            return Ok(());
        }
        if let Node::Send { to, .. } = node {
            if in_branch {
                if let Node::Var(v) = &**to {
                    if let Some((_, (srv, cargs))) =
                        self.spawn_map.iter().find(|(n, _)| n == v)
                    {
                        let key = (srv.clone(), cargs.len());
                        if self.mb_servers.contains(&key) {
                            return Err(Refusal::new(
                                "3004",
                                "send to mailbox server only in main/0 straight-line code"
                                    .to_string(),
                            ));
                        }
                    }
                }
            }
        }
        let branched = matches!(
            node,
            Node::Case { .. } | Node::Try { .. } | Node::Fun { .. } | Node::Comp { .. }
        );
        for child in node_children(node) {
            self.check_mb_branch_placement(&child, in_branch || branched)?;
        }
        Ok(())
    }

    /// Reset main's linear link/monitor state (called at the start of
    /// `lower_main` and `lower_tests`; both passes rebuild the same
    /// state in the same order).
    pub fn reset_mb_main_state(&mut self) {
        self.mb_links = Vec::new();
        self.mb_mons = Vec::new();
        self.mb_trap = false;
        self.mb_mon_next = 1;
    }

    pub fn pid_code(&self, pidvar: &str) -> Option<i64> {
        self.pid_codes
            .iter()
            .find(|(v, _)| v == pidvar)
            .map(|(_, c)| *c)
    }

    pub fn is_mb_server(&self, key: &FnKey) -> bool {
        self.mb_servers.contains(key)
    }

    /// Walk one main/0 statement for G5 forms. `in_branch` is true
    /// inside case/try/receive/fun/comp bodies, where link-family
    /// calls are refused (the link table is tracked linearly).
    fn scan_mb_main_stmt(
        &mut self,
        node: &Node,
        in_branch: bool,
        linked_targets: &mut HashSet<String>,
        uses: &mut bool,
    ) -> Result<(), Refusal> {
        if let Node::Call { module, name, args } = node {
            if module.is_none()
                && matches!(
                    name.as_str(),
                    "link" | "unlink" | "monitor" | "demonitor" | "process_flag"
                )
            {
                if in_branch {
                    return Err(Refusal::new(
                        "3004",
                        format!(
                            "{} only in main/0 straight-line code",
                            name
                        ),
                    ));
                }
                *uses = true;
                match name.as_str() {
                    "link" | "unlink" => {
                        if args.len() != 1 || !matches!(&args[0], Node::Var(_)) {
                            return Err(Refusal::new(
                                "3004",
                                format!("{}/1 target must be a pid variable", name),
                            ));
                        }
                        if let Node::Var(v) = &args[0] {
                            // The target must be a pid this module
                            // spawned (static pid code); linking an
                            // arbitrary variable is refused 3004.
                            if !self.spawn_map.iter().any(|(n, _)| n == v) {
                                return Err(Refusal::new(
                                    "3004",
                                    format!(
                                        "{}/1 target must be a spawn pid variable",
                                        name
                                    ),
                                ));
                            }
                            linked_targets.insert(v.clone());
                        }
                    }
                    "monitor" => {
                        if args.len() != 2
                            || !matches!(&args[0], Node::Atom(a) if a == "process")
                            || !matches!(&args[1], Node::Var(_))
                        {
                            return Err(Refusal::new(
                                "3004",
                                "only monitor(process, Pid) supported".to_string(),
                            ));
                        }
                        if let Node::Var(v) = &args[1] {
                            if !self.spawn_map.iter().any(|(n, _)| n == v) {
                                return Err(Refusal::new(
                                    "3004",
                                    "monitor/2 target must be a spawn pid variable"
                                        .to_string(),
                                ));
                            }
                            linked_targets.insert(v.clone());
                        }
                    }
                    _ => {}
                }
                return Ok(());
            }
        }
        if let Node::Receive { clauses, after } = node {
            if clauses.len() > 1 || after.is_some() {
                *uses = true;
            }
            // Link-family calls inside receive bodies are branched.
            for cl in clauses {
                for e in &cl.body {
                    self.scan_mb_main_stmt(e, true, linked_targets, uses)?;
                }
            }
            if let Some(a) = after {
                for e in &a.body {
                    self.scan_mb_main_stmt(e, true, linked_targets, uses)?;
                }
            }
            return Ok(());
        }
        let branched = matches!(
            node,
            Node::Case { .. }
                | Node::Try { .. }
                | Node::Fun { .. }
                | Node::Comp { .. }
        );
        for child in node_children(node) {
            self.scan_mb_main_stmt(
                &child,
                in_branch || branched,
                linked_targets,
                uses,
            )?;
        }
        Ok(())
    }

    /// Refuse link-family calls anywhere outside main/0.
    fn scan_mb_no_link(&self, node: &Node) -> Result<(), Refusal> {
        if let Node::Call { module, name, .. } = node {
            if module.is_none()
                && matches!(
                    name.as_str(),
                    "link" | "unlink" | "monitor" | "demonitor" | "process_flag"
                )
            {
                return Err(Refusal::new(
                    "3004",
                    format!("{} only in main/0", name),
                ));
            }
        }
        for child in node_children(node) {
            self.scan_mb_no_link(&child)?;
        }
        Ok(())
    }

    /// Validate a receive `after` tail. Returns its kind; refuses
    /// bad timeout shapes with 3003.
    pub fn validate_after(
        &mut self,
        after: &Option<Box<esa_ast::ReceiveAfter>>,
    ) -> Result<(AfterKind, Vec<Node>), Refusal> {
        match after {
            None => Ok((AfterKind::None, Vec::new())),
            Some(a) => match &a.timeout {
                Node::Int(n) => {
                    if *n < 0 {
                        return Err(Refusal::new(
                            "3003",
                            "receive after timeout must be >= 0".to_string(),
                        ));
                    }
                    if *n == 0 {
                        Ok((AfterKind::Zero, a.body.clone()))
                    } else {
                        Ok((AfterKind::Ms(*n), a.body.clone()))
                    }
                }
                // Unary minus on a literal (after -1): a negative
                // literal, refused by the >= 0 rule (3003).
                Node::UnOp { op, e } if op == "-" => match &**e {
                    Node::Int(_) => Err(Refusal::new(
                        "3003",
                        "receive after timeout must be >= 0".to_string(),
                    )),
                    _ => Err(Refusal::new(
                        "3003",
                        "receive after timeout must be an int literal or infinity"
                            .to_string(),
                    )),
                },
                Node::Atom(s) if s == "infinity" => {
                    Ok((AfterKind::Infinity, a.body.clone()))
                }
                _ => Err(Refusal::new(
                    "3003",
                    "receive after timeout must be an int literal or infinity"
                        .to_string(),
                )),
            },
        }
    }
}

/// True when the node tree contains an `exit/1` call.
pub fn contains_exit_call(node: &Node) -> bool {
    if let Node::Call { module, name, .. } = node {
        if module.is_none() && name == "exit" {
            return true;
        }
    }
    node_children(node).iter().any(contains_exit_call)
}

/// True when the node tree contains a receive-as-value
/// (`V = receive ... end`, a Match whose RHS is a receive).
/// G6: used by the collect-time receive scan.
pub fn contains_recv_value(node: &Node) -> bool {
    if let Node::Match { expr, .. } = node {
        if matches!(&**expr, Node::Receive { .. }) {
            return true;
        }
    }
    node_children(node).iter().any(contains_recv_value)
}

/// True when the node tree contains a call to the named function.
pub fn contains_call(node: &Node, fname: &str) -> bool {
    if let Node::Call { module, name, .. } = node {
        if module.is_none() && name == fname {
            return true;
        }
    }
    node_children(node).iter().any(|c| contains_call(c, fname))
}
