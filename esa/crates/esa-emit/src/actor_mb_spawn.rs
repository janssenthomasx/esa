//! Spawn-target validation (split out of actor_mb.rs in G8: the
//! file had hit the 700-line hard limit). G8 L15: a send to a
//! spawned function without receive is refused 3005.
use crate::{ node_children, Translator };
use esa_ast::{ Node, Refusal };

impl Translator {
    /// G8 L15: send to a spawned function without receive -> 3005.
    /// A spawn target that is not an actor_server has no receive at
    /// all, so a message sent to its pid can never be received.
    /// (Before G8 this surfaced as the opaque 4012 "cannot render
    /// type Unknown": a spawn-only function has no trace, so its
    /// return type is Unknown.) A spawn with no send is a different
    /// shape and keeps its current behaviour.
    pub(crate) fn check_spawn_sends(&self) -> Result<(), Refusal> {
        let spawns = self.spawn_map.clone();
        for (pidvar, (srv, cargs)) in &spawns {
            let key = (srv.clone(), cargs.len());
            let is_server = self
                .fns
                .iter()
                .any(|(k, i)| *k == key && i.kind == "actor_server");
            if is_server {
                continue;
            }
            if self.sends_to_pid(pidvar) {
                return Err(Refusal::new(
                    "3005",
                    format!(
                        "send to spawned function {} without receive (spawned function has no receive)",
                        srv
                    ),
                ));
            }
        }
        Ok(())
    }

    /// True when any function body sends a message to the pid variable
    /// `pidvar` (G8 L15: a send to a spawned non-server pid).
    fn sends_to_pid(&self, pidvar: &str) -> bool {
        for (_, clauses) in &self.module.funcs {
            for cl in clauses {
                for e in &cl.body {
                    if self.node_sends_to_pid(e, pidvar) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn node_sends_to_pid(&self, node: &Node, pidvar: &str) -> bool {
        if let Node::Send { to, .. } = node {
            if let Node::Var(v) = &**to {
                if v == pidvar {
                    return true;
                }
            }
        }
        for child in node_children(node) {
            if self.node_sends_to_pid(&child, pidvar) {
                return true;
            }
        }
        false
    }
}
