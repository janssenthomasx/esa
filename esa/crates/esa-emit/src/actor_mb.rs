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
//!   link/monitor/trap sub-form, 3005 send to a spawned function
//!   without receive. 3002 keeps its old meanings.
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

    /// Refuse receives and mb-server sends inside branches of
    /// main/0 (see collect_mb). Receive clause bodies are not
    /// branches for this check: a top-level receive is skipped by
    /// lower_tests, so sends inside its bodies never reach the
    /// @test body.
    pub(crate) fn check_mb_branch_placement(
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
        // G14 (C2): main's monitor ids start past the ids
        // pre-assigned to link-helper monitors (mb_mon_base).
        self.mb_mon_next = self.mb_mon_base;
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
    pub(crate) fn scan_mb_main_stmt(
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
                            // G13 (C9): any spawn/spawn_link pid
                            // counts, not only server spawns.
                            if !self.spawn_pids.contains(v) {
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
                            // G13 (C9): any spawn/spawn_link pid
                            // counts, not only server spawns.
                            if !self.spawn_pids.contains(v) {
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
        if let Node::Call { module, name, args } = node {
            if module.is_none() {
                let ckey: FnKey = (name.clone(), args.len());
                if let Some(params) = self.link_params.get(&ckey).cloned() {
                    // G14 (C2): a call to a link-helper from
                    // main/0. Straight-line only (the bookkeeping
                    // is applied linearly at the call site); every
                    // link parameter's actual must be a spawn pid,
                    // which also makes its server an mb-server
                    // candidate. The bookkeeping itself is applied
                    // at lowering time (see lower_call).
                    if in_branch {
                        return Err(Refusal::new(
                            "3004",
                            format!(
                                "link helper {} only in main/0 straight-line code",
                                name
                            ),
                        ));
                    }
                    *uses = true;
                    for p in &params {
                        match args.get(p.idx) {
                            Some(Node::Var(v)) if self.spawn_pids.contains(v) => {
                                linked_targets.insert(v.clone());
                            }
                            _ => {
                                return Err(Refusal::new(
                                    "3004",
                                    format!(
                                        "link helper {} argument {} must be a spawn pid variable",
                                        name, p.idx
                                    ),
                                ));
                            }
                        }
                    }
                    // Fall through to the generic recursion below
                    // (the call's other arguments may hold nested
                    // calls).
                }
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

    /// G14 (C2): validate link-family calls in a non-main function
    /// body. link/unlink/monitor on a formal parameter are allowed
    /// (recorded in link_params during infer()); any other
    /// link-family call — a non-parameter target, process_flag,
    /// demonitor — is still refused 3004. A call to a link-helper
    /// from a non-main function is refused 3004 (its bookkeeping
    /// can only be applied at a main/0 call site). Link-family
    /// calls in branches are refused, as in main/0 (the
    /// bookkeeping is applied linearly at the call site).
    pub(crate) fn scan_link_params(
        &self,
        params: &[Node],
        node: &Node,
        in_branch: bool,
    ) -> Result<(), Refusal> {
        if let Node::Call { module, name, args } = node {
            if module.is_none() {
                match name.as_str() {
                    "link" | "unlink" | "monitor" => {
                        if in_branch {
                            return Err(Refusal::new(
                                "3004",
                                format!(
                                    "{} in a link helper must be in straight-line code",
                                    name
                                ),
                            ));
                        }
                        let is_param = |v: &str| {
                            params.iter().any(|p| {
                                matches!(p, Node::Var(pv) if pv == v)
                            })
                        };
                        let ok = match name.as_str() {
                            "link" | "unlink" => {
                                args.len() == 1
                                    && matches!(&args[0], Node::Var(v) if is_param(v))
                            }
                            _ => {
                                args.len() == 2
                                    && matches!(&args[0], Node::Atom(a) if a == "process")
                                    && matches!(&args[1], Node::Var(v) if is_param(v))
                            }
                        };
                        if !ok {
                            return Err(Refusal::new(
                                "3004",
                                format!("{} only in main/0", name),
                            ));
                        }
                    }
                    "demonitor" | "process_flag" => {
                        return Err(Refusal::new(
                            "3004",
                            format!("{} only in main/0", name),
                        ));
                    }
                    _ => {
                        let ckey: FnKey = (name.clone(), args.len());
                        if self.link_params.contains_key(&ckey) {
                            return Err(Refusal::new(
                                "3004",
                                format!(
                                    "link helper {} must be called from main/0",
                                    name
                                ),
                            ));
                        }
                    }
                }
            }
        }
        if let Node::Receive { clauses, after } = node {
            for cl in clauses {
                for e in &cl.body {
                    self.scan_link_params(params, e, true)?;
                }
            }
            if let Some(a) = after {
                for e in &a.body {
                    self.scan_link_params(params, e, true)?;
                }
            }
            return Ok(());
        }
        let branched = matches!(
            node,
            Node::Case { .. } | Node::Try { .. } | Node::Fun { .. } | Node::Comp { .. }
        );
        for child in node_children(node) {
            self.scan_link_params(params, &child, in_branch || branched)?;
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

/// Collect the local (module-None) call targets in the node tree
/// into `out` as (name, arity) keys. G7 item B: the mb-client
/// call-graph pass in collect_mb.
pub fn collect_local_call_keys(node: &Node, out: &mut HashSet<FnKey>) {
    if let Node::Call { module, name, args } = node {
        if module.is_none() {
            out.insert((name.clone(), args.len()));
        }
    }
    for c in node_children(node) {
        collect_local_call_keys(&c, out);
    }
}
