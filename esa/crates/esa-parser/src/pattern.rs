//! Pattern parsing (mirrors Python Parser.parse_pattern and friends).
use crate::{tok_val_repr, Parser};
use esa_ast::{BinSize, Node, Refusal};
use esa_lexer::TokKind;

impl Parser {
    pub fn parse_pattern(&mut self) -> Result<Node, Refusal> {
        let t = self.peek(0);
        if t.kind == TokKind::Int {
            self.next();
            return Ok(Node::Int(t.as_int()));
        }
        if t.kind == TokKind::Float {
            self.next();
            return Ok(Node::Float(t.as_float()));
        }
        if t.kind == TokKind::Str {
            self.next();
            return Ok(Node::BinStr(t.as_str().to_string()));
        }
        if t.kind == TokKind::Atom {
            self.next();
            return Ok(Node::Atom(t.as_str().to_string()));
        }
        if t.kind == TokKind::Var {
            self.next();
            if self.at_op("(") {
                return Err(Refusal::new(
                    "4007",
                    "calling a fun variable not supported".to_string(),
                ));
            }
            return Ok(Node::Var(t.as_str().to_string()));
        }
        if self.at_op("{") {
            self.next();
            let mut items = Vec::new();
            if !self.at_op("}") {
                items.push(self.parse_pattern()?);
                while self.at_op(",") {
                    self.next();
                    items.push(self.parse_pattern()?);
                }
            }
            self.eat_op("}")?;
            return Ok(Node::Tuple(items));
        }
        if self.at_op("[") {
            return self.parse_list_pattern();
        }
        if self.at_op("<<") {
            return self.parse_bin_pattern();
        }
        if self.at_op("#") {
            self.next();
            if self.peek(0).kind == TokKind::Atom {
                // G14 (C3): a record pattern `#person{...}`.
                return self.parse_record_pattern();
            }
            return Err(Refusal::new(
                "4002",
                format!("bad pattern {} (line {})", tok_val_repr(&t), t.line),
            ));
        }
        if self.at_op("-") {
            self.next();
            let n = self.next();
            if n.kind != TokKind::Int && n.kind != TokKind::Float {
                return Err(Refusal::new(
                    "4012",
                    format!("bad negative pattern (line {})", t.line),
                ));
            }
            return Ok(match n.kind {
                TokKind::Int => Node::Int(-n.as_int()),
                _ => Node::Float(-n.as_float()),
            });
        }
        Err(Refusal::new(
            "4012",
            format!("bad pattern {} (line {})", tok_val_repr(&t), t.line),
        ))
    }

    /// G14 (C3): record pattern `#person{f = P, ...}` desugars to
    /// the tuple pattern `{person, P1, P2, ...}` in definition order
    /// (omitted fields become `_`). Unknown record/field, or a
    /// repeated field, is 4002. The current token is the record
    /// name atom (the `#` was consumed by the caller).
    pub fn parse_record_pattern(&mut self) -> Result<Node, Refusal> {
        let name = self.next().as_str().to_string();
        let def = self.record_def(&name).ok_or_else(|| {
            Refusal::new("4002", format!("unknown record {}", name))
        })?.clone();
        self.eat_op("{")?;
        let mut given: Vec<(String, Node)> = Vec::new();
        if !self.at_op("}") {
            loop {
                let f = self.next();
                if f.kind != TokKind::Atom {
                    return Err(Refusal::new(
                        "4002",
                        format!("record field name must be an atom (line {})", f.line),
                    ));
                }
                let fname = f.as_str().to_string();
                if !def.fields.iter().any(|rf| rf.name == fname) {
                    return Err(Refusal::new(
                        "4002",
                        format!("unknown field {} in record {}", fname, name),
                    ));
                }
                if given.iter().any(|(n, _)| n == &fname) {
                    return Err(Refusal::new(
                        "4002",
                        format!("repeated field {} in record {}", fname, name),
                    ));
                }
                self.eat_op("=")?;
                let p = self.parse_pattern()?;
                given.push((fname, p));
                if self.at_op(",") {
                    self.next();
                    continue;
                }
                break;
            }
        }
        self.eat_op("}")?;
        let mut items: Vec<Node> = vec![Node::Atom(name)];
        for rf in &def.fields {
            match given.iter().find(|(n, _)| n == &rf.name) {
                Some((_, p)) => items.push(p.clone()),
                None => items.push(Node::Var("_".to_string())),
            }
        }
        Ok(Node::Tuple(items))
    }

    pub fn parse_list_pattern(&mut self) -> Result<Node, Refusal> {
        self.eat_op("[")?;
        if self.at_op("]") {
            self.next();
            return Ok(Node::List { items: Vec::new(), tail: None });
        }
        let mut items = vec![self.parse_pattern()?];
        let mut tail = None;
        while self.at_op(",") {
            self.next();
            items.push(self.parse_pattern()?);
        }
        if self.at_op("|") {
            self.next();
            tail = Some(Box::new(self.parse_pattern()?));
        }
        self.eat_op("]")?;
        Ok(Node::List { items, tail })
    }

    pub fn parse_bin_pattern(&mut self) -> Result<Node, Refusal> {
        self.eat_op("<<")?;
        let mut segs = Vec::new();
        if !self.at_op(">>") {
            segs.push(self.parse_bin_seg(true)?);
            while self.at_op(",") {
                self.next();
                segs.push(self.parse_bin_seg(true)?);
            }
        }
        self.eat_op(">>")?;
        Ok(Node::Bin { segs })
    }

    pub fn parse_bin_seg(&mut self, in_pat: bool) -> Result<Node, Refusal> {
        if self.peek(0).kind == TokKind::Str {
            let t = self.next();
            return Ok(Node::BinStr(t.as_str().to_string()));
        }
        let e = if in_pat {
            self.parse_pattern()?
        } else {
            // segment value: primary only, so '/binary' is not read as '/'
            let e = self.parse_unary()?;
            if !(self.at_op(":")
                || self.at_op("/")
                || self.at_op(",")
                || self.at_op(">>"))
            {
                return Err(Refusal::new(
                    "4004",
                    "complex binary segment expression".to_string(),
                ));
            }
            e
        };
        let mut size = BinSize::None;
        let mut typ = "integer".to_string();
        if self.at_op(":") {
            self.next();
            if self.peek(0).kind == TokKind::Int {
                size = BinSize::Lit(self.next().as_int());
            } else if self.peek(0).kind == TokKind::Var {
                size = BinSize::Var(self.next().as_str().to_string());
            } else {
                return Err(Refusal::new(
                    "4004",
                    "binary size must be literal or var".to_string(),
                ));
            }
            if self.at_op("/") {
                self.next();
                let tt = self.next();
                if tt.kind != TokKind::Atom
                    || !matches!(
                        tt.as_str(),
                        "integer" | "binary" | "utf8" | "float"
                    )
                {
                    return Err(Refusal::new(
                        "4004",
                        format!(
                            "binary type {} not supported",
                            tok_val_repr(&tt)
                        ),
                    ));
                }
                typ = tt.as_str().to_string();
            }
        } else if self.at_op("/") {
            self.next();
            let tt = self.next();
            if tt.kind != TokKind::Atom
                || !matches!(tt.as_str(), "binary" | "integer")
            {
                return Err(Refusal::new(
                    "4004",
                    format!("binary type {} not supported", tok_val_repr(&tt)),
                ));
            }
            typ = tt.as_str().to_string();
        }
        Ok(Node::BinSeg { e: Box::new(e), size, typ })
    }
}
