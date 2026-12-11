//! Parser for the Erlang subset (mirrors Python Parser).
use esa_ast::{CaseClause, FnClause, Module, Node, RecordDef, RecordField, Refusal};
use esa_lexer::{lex, Tok, TokKind, TokVal};

pub mod expr;
mod guarded_if;
pub mod pattern;

/// Python repr of a token value, for error messages.
pub fn tok_val_repr(t: &Tok) -> String {
    match &t.val {
        TokVal::Int(i) => i.to_string(),
        TokVal::Float(f) => esa_ast::ty::py_repr_f64(*f),
        TokVal::Text(s) => {
            let mut out = String::from("'");
            for c in s.chars() {
                match c {
                    '\\' => out.push_str("\\\\"),
                    '\'' => out.push_str("\\'"),
                    '\n' => out.push_str("\\n"),
                    '\t' => out.push_str("\\t"),
                    '\r' => out.push_str("\\r"),
                    _ => out.push(c),
                }
            }
            out.push('\'');
            out
        }
        TokVal::None => "None".to_string(),
    }
}

pub struct Parser {
    pub toks: Vec<Tok>,
    pub i: usize,
    /// G13 (K2): fresh-temp counter for parser desugars (map
    /// patterns); per source file.
    pub tmp_n: usize,
    /// The limited mixed Boolean grammar must not alter guard parsing.
    in_guard: bool,
    /// G14 (C3): record definitions seen so far in this file
    /// (`-record` must precede use, Erlang convention). The
    /// expression/pattern parsers desugar record forms against
    /// this table; parse_module copies it into Module.records.
    pub records: Vec<RecordDef>,
}

impl Parser {
    pub fn new(toks: Vec<Tok>) -> Parser {
        Parser { toks, i: 0, tmp_n: 0, in_guard: false, records: Vec::new() }
    }

    /// G14 (C3): the definition of record `name` seen so far, if any.
    pub fn record_def(&self, name: &str) -> Option<&RecordDef> {
        self.records.iter().find(|r| r.name == name)
    }

    /// G13 (K2): a fresh temp variable name for parser desugars.
    /// Capitalised (a real variable, not `_`-prefixed) so the
    /// emitter binds it.
    pub fn fresh_tmp(&mut self) -> String {
        let n = self.tmp_n;
        self.tmp_n += 1;
        format!("MapTmp{}", n)
    }

    pub fn peek(&self, off: usize) -> Tok {
        self.toks
            .get(self.i + off)
            .unwrap_or_else(|| self.toks.last().unwrap())
            .clone()
    }

    pub fn next(&mut self) -> Tok {
        let t = self.toks[self.i].clone();
        if self.i < self.toks.len() - 1 {
            self.i += 1;
        }
        t
    }

    pub fn at_op(&self, v: &str) -> bool {
        let t = self.peek(0);
        t.kind == TokKind::Op && t.as_str() == v
    }

    pub fn at_atom(&self, v: &str) -> bool {
        let t = self.peek(0);
        t.kind == TokKind::Atom && t.as_str() == v
    }

    pub fn at_eof(&self) -> bool {
        self.peek(0).kind == TokKind::Eof
    }

    pub fn eat_op(&mut self, v: &str) -> Result<Tok, Refusal> {
        if !self.at_op(v) {
            let t = self.peek(0);
            return Err(Refusal::new(
                "4012",
                format!(
                    "expected {:?}, got {} (line {})",
                    v,
                    tok_val_repr(&t),
                    t.line
                ),
            ));
        }
        Ok(self.next())
    }

    pub fn eat_atom(&mut self, v: &str) -> Result<Tok, Refusal> {
        if !self.at_atom(v) {
            let t = self.peek(0);
            return Err(Refusal::new(
                "4012",
                format!(
                    "expected {:?}, got {} (line {})",
                    v,
                    tok_val_repr(&t),
                    t.line
                ),
            ));
        }
        Ok(self.next())
    }

    // ---- module ----
    pub fn parse_module(&mut self) -> Result<Module, Refusal> {
        let mut module = Module {
            name: None,
            exports: Vec::new(),
            has_opaque_attributes: false,
            funcs: Vec::new(),
            records: Vec::new(),
        };
        while !self.at_eof() {
            if self.at_op("-") {
                self.next();
                let t = self.next();
                if t.kind != TokKind::Atom {
                    return Err(Refusal::new(
                        "4012",
                        format!("bad attribute (line {})", t.line),
                    ));
                }
                if t.as_str() == "module" {
                    self.eat_op("(")?;
                    let name = self.next();
                    module.name = Some(name.as_str().to_string());
                    self.eat_op(")")?;
                    self.eat_op(".")?;
                } else if t.as_str() == "export" {
                    self.eat_op("(")?;
                    self.eat_op("[")?;
                    while !self.at_op("]") {
                        let f = self.next();
                        self.eat_op("/")?;
                        let ar = self.next();
                        module
                            .exports
                            .push((f.as_str().to_string(), ar.as_int()));
                        if self.at_op(",") {
                            self.next();
                        }
                    }
                    self.eat_op("]")?;
                    self.eat_op(")")?;
                    self.eat_op(".")?;
                } else if t.as_str() == "record" {
                    // G14 (C3): `-record(Name, {f1, f2 = Default,
                    // ...}).` Record definitions must precede use.
                    let def = self.parse_record_def()?;
                    if self.record_def(&def.name).is_some() {
                        return Err(Refusal::new(
                            "4002",
                            format!("duplicate record {}", def.name),
                        ));
                    }
                    self.records.push(def.clone());
                    module.records.push(def);
                } else {
                    // Other attributes may change which functions are
                    // public (e.g. -compile(export_all) or an include).
                    // Keep skipping them, but do not infer privacy.
                    module.has_opaque_attributes = true;
                    let mut depth = 0i64;
                    loop {
                        let tk = self.next();
                        if tk.kind == TokKind::Op && matches!(tk.as_str(), "(" | "[" | "{") {
                            depth += 1;
                        } else if tk.kind == TokKind::Op
                            && matches!(tk.as_str(), ")" | "]" | "}")
                        {
                            depth -= 1;
                        } else if tk.kind == TokKind::Op && tk.as_str() == "." && depth == 0 {
                            break;
                        } else if tk.kind == TokKind::Eof {
                            break;
                        }
                    }
                }
            } else if self.peek(0).kind == TokKind::Atom {
                let clauses = self.parse_function()?;
                let key = (clauses[0].name.clone(), clauses[0].args.len());
                module.funcs.push((key, clauses));
            } else {
                let t = self.peek(0);
                return Err(Refusal::new(
                    "4012",
                    format!("unexpected {} (line {})", tok_val_repr(&t), t.line),
                ));
            }
        }
        Ok(module)
    }

    /// G14 (C3): `-record(Name, {f1, f2 = Default, ...}).`
    /// Defaults must be literals (Int/Float/Atom/Str); anything
    /// else is refused 4012 at definition time. The current token
    /// is `(` after `-record`.
    pub fn parse_record_def(&mut self) -> Result<RecordDef, Refusal> {
        self.eat_op("(")?;
        let n = self.next();
        if n.kind != TokKind::Atom {
            return Err(Refusal::new(
                "4012",
                format!("record name must be an atom (line {})", n.line),
            ));
        }
        let name = n.as_str().to_string();
        self.eat_op(",")?;
        self.eat_op("{")?;
        let mut fields: Vec<RecordField> = Vec::new();
        if !self.at_op("}") {
            loop {
                let f = self.next();
                if f.kind != TokKind::Atom {
                    return Err(Refusal::new(
                        "4012",
                        format!(
                            "record field name must be an atom (line {})",
                            f.line
                        ),
                    ));
                }
                let fname = f.as_str().to_string();
                if fields.iter().any(|rf| rf.name == fname) {
                    return Err(Refusal::new(
                        "4002",
                        format!("repeated field {} in record {}", fname, name),
                    ));
                }
                let default = if self.at_op("=") {
                    self.next();
                    let d = self.parse_expr(0)?;
                    match &d {
                        Node::Int(_)
                        | Node::Float(_)
                        | Node::Atom(_)
                        | Node::Str(_) => Some(d),
                        _ => {
                            return Err(Refusal::new(
                                "4012",
                                format!(
                                    "record default for {} must be a literal",
                                    fname
                                ),
                            ));
                        }
                    }
                } else {
                    None
                };
                fields.push(RecordField { name: fname, default });
                if self.at_op(",") {
                    self.next();
                    continue;
                }
                break;
            }
        }
        self.eat_op("}")?;
        self.eat_op(")")?;
        self.eat_op(".")?;
        Ok(RecordDef { name, fields })
    }

    pub fn parse_function(&mut self) -> Result<Vec<FnClause>, Refusal> {
        let mut clauses = Vec::new();
        loop {
            let name = self.next(); // atom
            self.eat_op("(")?;
            let mut args = Vec::new();
            if !self.at_op(")") {
                args.push(self.parse_pattern()?);
                while self.at_op(",") {
                    self.next();
                    args.push(self.parse_pattern()?);
                }
            }
            self.eat_op(")")?;
            let (guard, integer_guard_alternatives) = if self.at_atom("when") {
                self.next();
                let (tests, alternatives) = self.parse_alternative_guard("function")?;
                (Some(tests), alternatives)
            } else {
                (None, false)
            };
            self.eat_op("->")?;
            let body = self.parse_body(&[".", ";"])?;
            clauses.push(FnClause {
                name: name.as_str().to_string(),
                args,
                guard,
                integer_guard_alternatives,
                body,
            });
            if self.at_op(";") {
                self.next();
                continue;
            }
            self.eat_op(".")?;
            break;
        }
        Ok(clauses)
    }

    fn parse_alternative_guard(&mut self, kind: &str) -> Result<(Vec<Node>, bool), Refusal> {
        let saved = std::mem::replace(&mut self.in_guard, true);
        let result = (|| {
            let first = self.parse_guard_conjunction()?;
            if !self.at_op(";") {
                return Ok((first, false));
            }
            let mut groups = vec![first];
            while self.at_op(";") {
                if groups.len() == guarded_if::MAX_IF_GUARD_ALTERNATIVES {
                    return Err(Refusal::new("4008", format!("{kind} guard alternatives exceed the supported test budget")));
                }
                self.next();
                groups.push(self.parse_guard_conjunction()?);
            }
            let tests = guarded_if::join_integer_alternative_guards(groups, kind)?;
            Ok((tests, true))
        })();
        self.in_guard = saved;
        result
    }

    pub fn parse_guard(&mut self) -> Result<Vec<Node>, Refusal> {
        let saved = std::mem::replace(&mut self.in_guard, true);
        let result = self.parse_guard_tests();
        self.in_guard = saved;
        result
    }

    fn parse_guard_tests(&mut self) -> Result<Vec<Node>, Refusal> {
        let tests = self.parse_guard_conjunction()?;
        if self.at_op(";") {
            return Err(Refusal::new(
                "4003",
                format!(
                    "guard or (;) not supported (line {})",
                    self.peek(0).line
                ),
            ));
        }
        Ok(tests)
    }

    fn parse_guard_conjunction(&mut self) -> Result<Vec<Node>, Refusal> {
        let mut tests = vec![self.parse_expr(0)?];
        while self.at_op(",") {
            self.next();
            tests.push(self.parse_expr(0)?);
        }
        Ok(tests)
    }

    pub fn parse_body(&mut self, terms: &[&str]) -> Result<Vec<Node>, Refusal> {
        let mut exprs = vec![self.parse_match_or_expr()?];
        while self.at_op(",") {
            self.next();
            if terms.iter().any(|t| self.at_op(t)) {
                break;
            }
            // stop before terminators that are atoms too
            if self.at_atom("end") || self.at_atom("catch") || self.at_atom("of") {
                break;
            }
            exprs.push(self.parse_match_or_expr()?);
        }
        Ok(exprs)
    }

    /// G15 (K11): true when the `#{...}` at the cursor is a map
    /// pattern, i.e. `=` follows its closing `}`. Brace-depth
    /// scan over the token stream; strings are single tokens, so
    /// `{`/`}` inside them cannot confuse the count.
    fn map_pattern_followed_by_eq(&self) -> bool {
        let mut depth: i32 = 0;
        let mut k = self.i + 1; // the `{` after `#`
        while k < self.toks.len() {
            let t = &self.toks[k];
            if t.kind == TokKind::Op {
                if t.as_str() == "{" {
                    depth += 1;
                } else if t.as_str() == "}" {
                    depth -= 1;
                    if depth == 0 {
                        return k + 1 < self.toks.len()
                            && self.toks[k + 1].kind == TokKind::Op
                            && self.toks[k + 1].as_str() == "=";
                    }
                }
            }
            k += 1;
        }
        false
    }

    pub fn parse_match_or_expr(&mut self) -> Result<Node, Refusal> {
        // G13 (K2): a map pattern `#{K := P, ...} = M` desugars to
        // a begin block (see parse_map_pattern_match); it must be
        // intercepted before parse_pattern, which has no `#` shape.
        // G15 (K11): only route there when `=` follows the closing
        // `}` — a bare map literal at body start (`mk() ->
        // #{a => 1}.`) was misrouted here and refused with the
        // misleading "map pattern uses K := P".
        if self.at_op("#")
            && self.peek(1).kind == TokKind::Op
            && self.peek(1).as_str() == "{"
            && self.map_pattern_followed_by_eq()
        {
            return self.parse_map_pattern_match();
        }
        let save = self.i;
        match self.parse_pattern() {
            Ok(pat) => {
                if self.at_op("=") {
                    self.next();
                    let rhs = self.parse_expr(0)?;
                    return Ok(Node::Match { pat: Box::new(pat), expr: Box::new(rhs) });
                }
                self.i = save;
                self.parse_expr(0)
            }
            Err(_) => {
                self.i = save;
                self.parse_expr(0)
            }
        }
    }

    /// G13 (K2): `#{K := P, ...} = M` desugars to a begin block
    /// that binds M to a fresh temp, binds each pattern P to
    /// `maps:get(K, Temp)`, and yields the map itself (the value of
    /// the original match). A `=>` entry is a literal shape, refused
    /// 4012 (patterns use `:=`).
    pub fn parse_map_pattern_match(&mut self) -> Result<Node, Refusal> {
        self.next(); // `#`
        self.eat_op("{")?;
        let mut entries: Vec<(Node, Node)> = Vec::new();
        if !self.at_op("}") {
            loop {
                let k = self.parse_expr(0)?;
                if self.at_op("=>") {
                    return Err(Refusal::new(
                        "4012",
                        "map pattern uses K := P, not K => V".to_string(),
                    ));
                }
                self.eat_op(":=")?;
                let pat = self.parse_pattern()?;
                entries.push((k, pat));
                if self.at_op(",") {
                    self.next();
                    continue;
                }
                break;
            }
        }
        self.eat_op("}")?;
        self.eat_op("=")?;
        let rhs = self.parse_expr(0)?;
        let tmp = self.fresh_tmp();
        let mut body: Vec<Node> = Vec::new();
        body.push(Node::Match {
            pat: Box::new(Node::Var(tmp.clone())),
            expr: Box::new(rhs),
        });
        for (k, pat) in entries {
            body.push(Node::Match {
                pat: Box::new(pat),
                expr: Box::new(Node::Call {
                    module: Some("maps".to_string()),
                    name: "get".to_string(),
                    args: vec![k, Node::Var(tmp.clone())],
                }),
            });
        }
        body.push(Node::Var(tmp));
        Ok(Node::Begin { body })
    }

    pub fn parse_clause_body(&mut self) -> Result<CaseClause, Refusal> {
        self.parse_case_or_receive_clause(false)
    }

    fn parse_case_or_receive_clause(&mut self, ordinary_case: bool) -> Result<CaseClause, Refusal> {
        let pat = self.parse_pattern()?;
        let (guard, integer_case_guards) = if self.at_atom("when") {
            self.next();
            if ordinary_case {
                let (tests, alternatives) = self.parse_alternative_guard("case")?;
                (Some(tests), alternatives)
            } else {
                (Some(self.parse_guard()?), false)
            }
        } else {
            (None, false)
        };
        self.eat_op("->")?;
        let body = self.parse_body(&[";", "end"])?;
        Ok(CaseClause { from_if: false, integer_case_guards, pat, guard, body })
    }
}

pub fn parse_source(text: &str) -> Result<Module, Refusal> {
    let toks = lex(text)?;
    Parser::new(toks).parse_module()
}
