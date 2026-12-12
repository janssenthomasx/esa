//! AST nodes (mirrors Python dict nodes with a 'k' key).
/// A function key: (name, arity).
pub type FnKey = (String, usize);

/// Binary segment size: None, a literal, or a variable.
#[derive(Debug, Clone, PartialEq)]
pub enum BinSize {
    None,
    Lit(i64),
    Var(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Int(i64),
    Float(f64),
    Atom(String),
    Var(String),
    /// String literal expression ("...").
    Str(String),
    /// String literal in a pattern / binary segment ("..." as bytes).
    BinStr(String),
    Tuple(Vec<Node>),
    List {
        items: Vec<Node>,
        tail: Option<Box<Node>>,
    },
    Bin {
        segs: Vec<Node>,
    },
    /// Binary segment: value expr, size, type.
    BinSeg {
        e: Box<Node>,
        size: BinSize,
        typ: String,
    },
    Call {
        module: Option<String>,
        name: String,
        args: Vec<Node>,
    },
    BinOp {
        op: String,
        l: Box<Node>,
        r: Box<Node>,
    },
    UnOp {
        op: String,
        e: Box<Node>,
    },
    Case {
        expr: Box<Node>,
        clauses: Vec<CaseClause>,
    },
    Match {
        pat: Box<Node>,
        expr: Box<Node>,
    },
    Comp {
        expr: Box<Node>,
        gens: Vec<(Option<Node>, Node)>,
    },
    Fun {
        params: Vec<Node>,
        body: Vec<Node>,
    },
    FunRef {
        name: String,
        arity: i64,
    },
    Receive {
        clauses: Vec<CaseClause>,
        /// G5: optional `after Timeout -> Body` clause. None when the
        /// source has no after. Timeout is the raw parsed node
        /// (Int literal, `infinity` atom, or another shape the
        /// emitter refuses with 3003). Boxed: Node and ReceiveAfter
        /// are mutually recursive, so the field must be indirect.
        after: Option<Box<ReceiveAfter>>,
    },
    Try {
        body: Vec<Node>,
        /// `of` clauses (`try Body of Pat -> ... end`); empty for a
        /// plain `try Body catch ... end` (G13 C8).
        of_clauses: Vec<CaseClause>,
        catch_body: Vec<Node>,
    },
    Send {
        to: Box<Node>,
        msg: Box<Node>,
    },
    Begin {
        body: Vec<Node>,
    },
    /// Synthetic node: the recursive call replaced in listrec lowering.
    Acc,
}

impl Node {
    /// The Python 'k' tag, for error messages.
    pub fn kind(&self) -> &'static str {
        match self {
            Node::Int(_) => "int",
            Node::Float(_) => "float",
            Node::Atom(_) => "atom",
            Node::Var(_) => "var",
            Node::Str(_) => "str",
            Node::BinStr(_) => "binstr",
            Node::Tuple(_) => "tuple",
            Node::List { .. } => "list",
            Node::Bin { .. } => "bin",
            Node::BinSeg { .. } => "binseg",
            Node::Call { .. } => "call",
            Node::BinOp { .. } => "binop",
            Node::UnOp { .. } => "unop",
            Node::Case { .. } => "case",
            Node::Match { .. } => "match",
            Node::Comp { .. } => "comp",
            Node::Fun { .. } => "fun",
            Node::FunRef { .. } => "funref",
            Node::Receive { .. } => "receive",
            Node::Try { .. } => "try",
            Node::Send { .. } => "send",
            Node::Begin { .. } => "begin",
            Node::Acc => "acc",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaseClause {
    /// An ordinary integer if lowered through the existing case chain.
    pub from_if: bool,
    /// The enclosing ordinary case contains checked integer guard alternatives.
    pub integer_case_guards: bool,
    pub pat: Node,
    pub guard: Option<Vec<Node>>,
    pub body: Vec<Node>,
}

/// G5: a `receive ... after Timeout -> Body end` tail.
#[derive(Debug, Clone, PartialEq)]
pub struct ReceiveAfter {
    pub timeout: Node,
    pub body: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnClause {
    pub name: String,
    pub args: Vec<Node>,
    pub guard: Option<Vec<Node>>,
    /// A checked, ordered disjunction of ordinary integer guard groups.
    pub integer_guard_alternatives: bool,
    pub body: Vec<Node>,
}

impl FnClause {
    /// In f([H | T], [H | U]), the second H is a match, not a new
    /// binding. The anonymous variable _ is fresh at every occurrence.
    /// This profile does not compare list tails or nested patterns.
    pub fn paired_list_heads(&self) -> Result<bool, crate::Refusal> {
        if let [
            Node::List { items: xs, tail: xt },
            Node::List { items: ys, tail: yt },
        ] = self.args.as_slice() {
            if let ([Node::Var(x)], [Node::Var(y)], Some(Node::Var(t)), Some(Node::Var(u))) =
                (xs.as_slice(), ys.as_slice(), xt.as_deref(), yt.as_deref())
            {
                if x != "_" && x == y && t != x && u != x && (t == "_" || t != u) {
                    return Ok(true);
                }
            }
        }

        // Outside the proved pair, do not silently rebind a direct
        // list variable to a second head, tail or whole parameter.
        let unsupported = || crate::Refusal::new("4014",
            "repeated list variables need two single heads and independent variable tails".into());
        let mut bound = std::collections::HashSet::new();
        for arg in &self.args {
            if let Node::List { items, tail } = arg {
                for part in items.iter().chain(tail.as_deref()) {
                    if let Node::Var(v) = part {
                        if v != "_" && !bound.insert(v) {
                            return Err(unsupported());
                        }
                    }
                }
            }
        }
        if self.args.iter().any(|p| matches!(p, Node::Var(v) if bound.contains(v))) {
            return Err(unsupported());
        }
        Ok(false)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub name: Option<String>,
    pub exports: Vec<(String, i64)>,
    /// An uninspected source attribute could export additional functions.
    pub has_opaque_attributes: bool,
    /// Functions in source order.
    pub funcs: Vec<(FnKey, Vec<FnClause>)>,
    /// G14 (C3): record definitions from `-record(...)`, in
    /// source order. The parser desugars record forms to tuples
    /// and element/2 calls; the emitter reads the definitions
    /// here to lay out the `Rec_<name>` structs.
    pub records: Vec<RecordDef>,
}

impl Module {
    pub fn get_func(&self, key: &FnKey) -> Option<&Vec<FnClause>> {
        self.funcs.iter().find(|(k, _)| k == key).map(|(_, c)| c)
    }
    pub fn has_func(&self, key: &FnKey) -> bool {
        self.get_func(key).is_some()
    }
    /// G14 (C3): the definition of record `name`, if any.
    pub fn get_record(&self, name: &str) -> Option<&RecordDef> {
        self.records.iter().find(|r| r.name == name)
    }
}

/// G14 (C3): a record definition from `-record(Name, {f, ...})`.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordDef {
    pub name: String,
    pub fields: Vec<RecordField>,
}

/// G14 (C3): one field of a record definition.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordField {
    pub name: String,
    /// Default value (a literal), or None (the field defaults to
    /// the `undefined` atom when omitted at construction).
    pub default: Option<Node>,
}
