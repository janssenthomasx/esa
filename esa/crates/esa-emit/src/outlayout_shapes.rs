//! Result-shape helpers for output layout — split out of
//! outlayout.rs (700-line file cap, G46).
use crate::layout::Shape;
use crate::Translator;
use esa_ast::{FnClause, FnKey, Node, Ty};

impl Translator {
    pub(crate) fn collect_result_shapes(&self, key: &FnKey) -> Vec<Shape> {
        let mut shapes = Vec::new();
        if let Some(clauses) = self.module.get_func(key) {
            for cl in clauses {
                let last = &cl.body[cl.body.len() - 1];
                shapes.extend(self.result_shapes_of(last));
            }
        }
        shapes
    }

    fn result_shapes_of(&self, node: &Node) -> Vec<Shape> {
        match node {
            Node::Tuple(items) => {
                if !items.is_empty() {
                    if let Node::Atom(a) = &items[0] {
                        return vec![Shape::TupleAtom(a.clone(), items[1..].to_vec())];
                    }
                }
                vec![Shape::TuplePlain(items.clone())]
            }
            Node::Atom(a) => vec![Shape::Atom(a.clone())],
            Node::Case { clauses, .. } => {
                let mut out = Vec::new();
                for cl in clauses {
                    out.extend(self.result_shapes_of(&cl.body[cl.body.len() - 1]));
                }
                out
            }
            Node::Begin { body } => self.result_shapes_of(&body[body.len() - 1]),
            _ => vec![Shape::Scalar(node.clone())],
        }
    }

    /// G18 (K1): classify the collected result shapes as map-typed
    /// or not. Returns (all_map, any_map). A Scalar shape is
    /// map-typed when its node is a maps constructor call, or a
    /// variable bound (in the same clause) to one, or a map
    /// parameter; every other shape is not map-typed.
    pub(crate) fn map_result_shapes(&self, key: &FnKey, shapes: &[Shape]) -> (bool, bool) {
        if shapes.is_empty() {
            return (false, false);
        }
        let mut all = true;
        let mut any = false;
        for s in shapes {
            let m = match s {
                Shape::Scalar(n) => self.result_node_is_map(key, n),
                _ => false,
            };
            all = all && m;
            any = any || m;
        }
        (all, any)
    }

    fn result_node_is_map(&self, key: &FnKey, node: &Node) -> bool {
        match node {
            Node::Call { module, name, .. } => {
                module.as_deref() == Some("maps")
                    && matches!(name.as_str(), "from_list" | "put" | "update" | "remove" | "get")
            }
            Node::Var(v) => self.var_bound_to_map(key, v),
            _ => false,
        }
    }

    /// True when a variable is a map value: a parameter whose
    /// traced type converted to a MapOut, or a variable bound (in
    /// its clause, last binding wins) to a maps constructor call
    /// or a maps:get, or transitively to another map variable.
    /// A variable bound
    /// inside a case branch, or to any other expression, is not
    /// recognised — the return then refuses loudly downstream.
    fn var_bound_to_map(&self, key: &FnKey, var: &str) -> bool {
        let clauses = match self.module.get_func(key) {
            Some(c) => c,
            None => return false,
        };
        for cl in clauses {
            if self.var_is_map_param(key, cl, var) {
                return true;
            }
            if self.clause_binds_map(key, cl, var, 0) {
                return true;
            }
        }
        false
    }

    fn var_is_map_param(&self, key: &FnKey, cl: &FnClause, var: &str) -> bool {
        for (j, p) in cl.args.iter().enumerate() {
            if let Node::Var(pv) = p {
                if pv == var {
                    if let Some(Ty::Struct(s)) = self.fn_info(key).param_types.get(j) {
                        if self.is_map_out_ty(&Ty::Struct(s.clone())) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn clause_binds_map(
        &self,
        key: &FnKey,
        cl: &FnClause,
        var: &str,
        depth: usize,
    ) -> bool {
        if depth > 4 {
            return false;
        }
        // Last binding wins: scan the body in reverse.
        for stmt in cl.body.iter().rev() {
            if let Node::Match { pat, expr } = stmt {
                if let Node::Var(v) = &**pat {
                    if v == var {
                        return self.expr_is_map(key, cl, expr, depth);
                    }
                }
            }
        }
        false
    }

    fn expr_is_map(&self, key: &FnKey, cl: &FnClause, node: &Node, depth: usize) -> bool {
        match node {
            Node::Call { module, name, .. } => {
                module.as_deref() == Some("maps")
                    && matches!(name.as_str(), "from_list" | "put" | "update" | "remove" | "get")
            }
            Node::Var(v) => {
                self.var_is_map_param(key, cl, v)
                    || self.clause_binds_map(key, cl, v, depth + 1)
            }
            _ => false,
        }
    }

    /// G26 (A): true when every clause of `key` returns a
    /// maps:keys/1 or maps:values/1 result on a RUNTIME map — the
    /// case where the emitter stores string keys/values as Bytes
    /// while the tracer types them as char lists. Used by the list
    /// branch of derive_output_layout to record the out-struct
    /// element type as Bytes.
    pub(crate) fn all_clauses_runtime_keys_values(&self, key: &FnKey) -> bool {
        let Some(clauses) = self.module.get_func(key) else {
            return false;
        };
        if clauses.is_empty() {
            return false;
        }
        clauses.iter().all(|cl| {
            cl.body
                .last()
                .map(|last| self.node_is_runtime_keys_values(key, cl, last, 0))
                .unwrap_or(false)
        })
    }

    /// G26 (A): is `node` (a clause's returned value) a
    /// maps:keys/1 or maps:values/1 result on a runtime map?
    /// A Case/Begin returns one when every branch does; a
    /// variable returns one when it is bound (in-clause, last
    /// binding wins) to such a result; anything else is not.
    fn node_is_runtime_keys_values(
        &self,
        key: &FnKey,
        cl: &FnClause,
        node: &Node,
        depth: usize,
    ) -> bool {
        if depth > 4 {
            return false;
        }
        match node {
            Node::Call { module, name, args } => {
                if module.as_deref() == Some("maps")
                    && matches!(name.as_str(), "keys" | "values")
                    && args.len() == 1
                {
                    self.node_is_runtime_map(key, cl, &args[0], depth)
                } else {
                    false
                }
            }
            Node::Var(v) => self.clause_binds_runtime_keys_values(key, cl, v, depth),
            Node::Match { expr, .. } => {
                self.node_is_runtime_keys_values(key, cl, expr, depth + 1)
            }
            Node::Case { clauses, .. } => clauses.iter().all(|c| {
                c.body
                    .last()
                    .map(|last| self.node_is_runtime_keys_values(key, cl, last, depth + 1))
                    .unwrap_or(false)
            }),
            Node::Begin { body } => body
                .last()
                .map(|last| self.node_is_runtime_keys_values(key, cl, last, depth + 1))
                .unwrap_or(false),
            _ => false,
        }
    }

    /// G26 (A): is variable `var` bound (in-clause, last binding
    /// wins) to a runtime maps:keys/values result?
    fn clause_binds_runtime_keys_values(
        &self,
        key: &FnKey,
        cl: &FnClause,
        var: &str,
        depth: usize,
    ) -> bool {
        if depth > 4 {
            return false;
        }
        for stmt in cl.body.iter().rev() {
            if let Node::Match { pat, expr } = stmt {
                if let Node::Var(v) = &**pat {
                    if v == var {
                        return self.node_is_runtime_keys_values(key, cl, expr, depth + 1);
                    }
                }
            }
        }
        false
    }

    /// G26 (A): is `node` (a maps:keys/values map argument) a
    /// RUNTIME map in clause `cl`? A runtime map is one the
    /// emitter cannot evaluate statically: a map parameter, a
    /// variable bound to a maps constructor/get call on a runtime
    /// map, or a maps:put/update/remove/get on a runtime map. A
    /// literal map, a from_list of literal pairs, or a variable
    /// bound to one of those is STATIC (the emitter renders
    /// char-list keys). A plain call is conservatively STATIC:
    /// evaluable calls render statically, and an unevaluable one
    /// keeps the 4011. Unknown forms return false.
    fn node_is_runtime_map(
        &self,
        key: &FnKey,
        cl: &FnClause,
        node: &Node,
        depth: usize,
    ) -> bool {
        if depth > 4 {
            return false;
        }
        match node {
            Node::Var(v) => {
                if self.var_is_map_param(key, cl, v) {
                    return true;
                }
                if cl.args.iter().any(|a| matches!(a, Node::Var(pv) if pv == v)) {
                    return false;
                }
                for stmt in cl.body.iter().rev() {
                    if let Node::Match { pat, expr } = stmt {
                        if let Node::Var(bv) = &**pat {
                            if bv == v {
                                return self.expr_is_runtime_map(key, cl, expr, depth + 1);
                            }
                        }
                    }
                }
                false
            }
            Node::Call { module, name, args } => {
                if module.as_deref() != Some("maps") {
                    return false;
                }
                match (name.as_str(), args.len()) {
                    ("from_list", 1) => !Self::node_is_literal(&args[0]),
                    ("put", 3) | ("update", 3) => {
                        self.node_is_runtime_map(key, cl, &args[2], depth + 1)
                    }
                    ("remove", 2) => {
                        self.node_is_runtime_map(key, cl, &args[1], depth + 1)
                    }
                    ("get", 2) | ("get", 3) => {
                        self.node_is_runtime_map(key, cl, &args[1], depth + 1)
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// G26 (A): is `node` (a variable's binding expression) a
    /// runtime map? Mirrors node_is_runtime_map for bound values.
    fn expr_is_runtime_map(
        &self,
        key: &FnKey,
        cl: &FnClause,
        node: &Node,
        depth: usize,
    ) -> bool {
        self.node_is_runtime_map(key, cl, node, depth)
    }

    /// G26 (A): is `node` a literal (no variables, no calls)?
    fn node_is_literal(node: &Node) -> bool {
        match node {
            Node::Int(_) | Node::Float(_) | Node::Atom(_) | Node::Str(_)
            | Node::BinStr(_) => true,
            Node::Tuple(items) => items.iter().all(Self::node_is_literal),
            Node::List { items, tail } => {
                items.iter().all(Self::node_is_literal)
                    && tail
                        .as_ref()
                        .map(|t| Self::node_is_literal(t))
                        .unwrap_or(true)
            }
            Node::Bin { segs } => segs.iter().all(Self::node_is_literal),
            Node::BinSeg { e, .. } => Self::node_is_literal(e),
            _ => false,
        }
    }

    // ---------- input atom tables ----------

}
