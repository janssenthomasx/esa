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
