//! BL list-type recovery (G25: split out of lib.rs —
//! 700-line file cap).
use crate::{ node_children, Translator };
use esa_ast::ty::join_types;
use esa_ast::value::{ type_of_value, Env };
use esa_ast::{ FnKey, Node, Refusal, Ty };

impl Translator {
    /// G25: for a BL param, recover the List type its list form
    /// carries. The tracer's arg-join loses the List side when the
    /// first-seen type is Bytes, so re-scan every call site of
    /// this function in the module, evaluate the j-th argument,
    /// and join the List-typed ones (join_types takes the max
    /// capacity, like the tracer's own list join). A call site
    /// whose argument does not evaluate statically is skipped —
    /// its type is unknowable here; if no List-typed site is
    /// found, the slot falls back to a dummy [i64; 1] (never
    /// indexed, len 0). Conflicting list element types refuse
    /// 4011 instead of silently keeping the first.
    ///
    /// G25 fix: the same scan also decides whether the param is
    /// genuinely mixed (bl_mixed). A param is BL only when some
    /// call site passes a Bytes value AND some passes a List
    /// value, or some call site is not statically knowable (a
    /// variable — e.g. a helper forwarding a BL value, whose form
    /// the scan cannot see through). A param whose literal call
    /// sites are all one form is NOT mixed: it keeps its single
    /// type (G19 guard_isbinary fb/fl — binary-only stays Bytes,
    /// list-only stays a list). Without this, every is_binary-
    /// guarded param took the four-slot BL form and changed the
    /// G19 baseline signatures.
    pub(crate) fn collect_bl_list_ty(&mut self, key: &FnKey) -> Result<(), Refusal> {
        let js: Vec<usize> = self.fn_info(key).is_bin_param.clone();
        if js.is_empty() {
            return Ok(());
        }
        let funcs: Vec<(FnKey, Vec<esa_ast::FnClause>)> = self
            .module
            .funcs
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for j in js {
            let mut acc: Option<Ty> = None;
            let mut has_bytes = false;
            let mut has_list = false;
            let mut has_unknown = false;
            for (_, clauses) in &funcs {
                for cl in clauses {
                    let mut stack: Vec<Node> = cl.args.clone();
                    for stmt in &cl.body {
                        stack.push(stmt.clone());
                    }
                    if let Some(guard) = &cl.guard {
                        for t in guard {
                            stack.push(t.clone());
                        }
                    }
                    while let Some(node) = stack.pop() {
                        if let Node::Call { module, name, args } = &node {
                            if module.is_none()
                                && name == &key.0
                                && args.len() == key.1
                            {
                                if let Some(a) = args.get(j) {
                                    match self.ev.ev(a, &mut Env::new()) {
                                        Ok(sv) => {
                                            if let Ok(t) = type_of_value(&sv) {
                                                if matches!(t, Ty::List(..)) {
                                                    has_list = true;
                                                    acc = Some(match acc {
                                                        Some(prev) => {
                                                            join_types(&prev, &t)?
                                                        }
                                                        None => t,
                                                    });
                                                } else if t == Ty::Bytes {
                                                    has_bytes = true;
                                                }
                                                // Any other static
                                                // type (int, atom,
                                                // ...) is neither
                                                // form: it refuses
                                                // at the call site
                                                // and does not make
                                                // the param mixed.
                                            }
                                        }
                                        Err(_) => {
                                            // Not statically
                                            // knowable (a variable
                                            // forwarding a value):
                                            // the param may receive
                                            // either form.
                                            has_unknown = true;
                                        }
                                    }
                                }
                            }
                        }
                        stack.extend(node_children(&node));
                    }
                }
            }
            if let Some(t) = acc {
                self.fn_info_mut(key).bl_list_ty.push((j, t));
            }
            if (has_bytes && has_list) || has_unknown {
                self.fn_info_mut(key).bl_mixed.push(j);
            }
        }
        Ok(())
    }

}
