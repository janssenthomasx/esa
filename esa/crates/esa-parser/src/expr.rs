//! Expression parsing (mirrors Python Parser.parse_expr and friends).
use crate::{tok_val_repr, Parser};
use esa_ast::{Node, Refusal};
use esa_lexer::TokKind;

fn binprec(op: &str) -> Option<i64> {
    // NOTE (G4): Python's map has the key '=:= ' (trailing space),
    // which no token ever equals, so '=:= ' as an operator was
    // unreachable and `=:=` failed to parse anywhere ("expected
    // \"->\", got '=:='"). The evaluator and emitter already handle
    // "=:=" correctly, so the Rust parser now accepts it (precedence
    // 6, like the other comparisons); the stale '=:= ' entry is kept
    // harmlessly. Python (frozen) still cannot parse `=:=`.
    Some(match op {
        "!" => 1,
        "orelse" => 2,
        "andalso" => 3,
        "or" => 4,
        "and" => 5,
        "==" | "/=" | "=<" | "<" | ">" | ">=" | "=/=" | "=:=" => 6,
        "++" | "--" => 7,
        "+" | "-" => 8,
        "*" | "/" | "div" | "rem" => 9,
        "=:= " => 6,
        _ => return None,
    })
}

impl Parser {
    pub fn parse_expr(&mut self, minprec: i64) -> Result<Node, Refusal> {
        let mut lhs = self.parse_unary()?;
        loop {
            let t = self.peek(0);
            let mut op: Option<String> = None;
            if t.kind == TokKind::Op {
                if binprec(t.as_str()).is_some() {
                    op = Some(t.as_str().to_string());
                }
            } else if t.kind == TokKind::Atom {
                if binprec(t.as_str()).is_some() {
                    op = Some(t.as_str().to_string());
                }
            }
            let op = match op {
                None => break,
                Some(o) => o,
            };
            let prec = binprec(&op).unwrap();
            if prec < minprec {
                break;
            }
            self.next();
            let rhs = self.parse_expr(prec + 1)?;
            if op == "!" {
                lhs = Node::Send { to: Box::new(lhs), msg: Box::new(rhs) };
            } else {
                lhs = Node::BinOp { op, l: Box::new(lhs), r: Box::new(rhs) };
            }
        }
        Ok(lhs)
    }

    pub fn parse_unary(&mut self) -> Result<Node, Refusal> {
        if self.at_op("-") {
            self.next();
            let e = self.parse_unary()?;
            match e {
                Node::Int(v) => return Ok(Node::Int(-v)),
                Node::Float(v) => return Ok(Node::Float(-v)),
                _ => return Ok(Node::UnOp { op: "-".to_string(), e: Box::new(e) }),
            }
        }
        if self.at_atom("not") {
            self.next();
            return Ok(Node::UnOp {
                op: "not".to_string(),
                e: Box::new(self.parse_unary()?),
            });
        }
        self.parse_primary()
    }

    pub fn parse_primary(&mut self) -> Result<Node, Refusal> {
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
            return Ok(Node::Str(t.as_str().to_string()));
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
        if t.kind == TokKind::Atom {
            let name = t.as_str().to_string();
            self.next();
            if name == "true" || name == "false" {
                return Ok(Node::Atom(name));
            }
            if name == "case" {
                return self.parse_case();
            }
            if name == "receive" {
                return self.parse_receive();
            }
            if name == "try" {
                return self.parse_try();
            }
            if name == "fun" {
                return self.parse_fun();
            }
            if name == "if" {
                return Err(Refusal::new(
                    "4008",
                    "Erlang if expression not supported".to_string(),
                ));
            }
            if name == "begin" {
                let body = self.parse_body(&["end"])?;
                self.eat_atom("end")?;
                return Ok(Node::Begin { body });
            }
            if self.peek(0).kind == TokKind::Op && self.peek(0).as_str() == ":" {
                self.next();
                let f = self.next();
                if f.kind != TokKind::Atom {
                    return Err(Refusal::new(
                        "4012",
                        format!("bad remote call (line {})", t.line),
                    ));
                }
                let args = self.parse_call_args()?;
                return Ok(Node::Call {
                    module: Some(name),
                    name: f.as_str().to_string(),
                    args,
                });
            }
            if self.at_op("(") {
                // G5: `exit/1` passes through as a Call node; the
                // emitter allows it only in actor server bodies and
                // refuses it elsewhere with 4009. `throw` and `error`
                // stay refused at parse time.
                if matches!(name.as_str(), "throw" | "error") {
                    return Err(Refusal::new(
                        "4009",
                        format!("{}/1 not supported", name),
                    ));
                }
                let args = self.parse_call_args()?;
                return Ok(Node::Call { module: None, name, args });
            }
            return Ok(Node::Atom(name));
        }
        if self.at_op("(") {
            self.next();
            let e = self.parse_expr(0)?;
            self.eat_op(")")?;
            return Ok(e);
        }
        if self.at_op("{") {
            self.next();
            let mut items = Vec::new();
            if !self.at_op("}") {
                items.push(self.parse_expr(0)?);
                while self.at_op(",") {
                    self.next();
                    items.push(self.parse_expr(0)?);
                }
            }
            self.eat_op("}")?;
            return Ok(Node::Tuple(items));
        }
        if self.at_op("[") {
            return self.parse_list_expr();
        }
        if self.at_op("<<") {
            return self.parse_bin_expr();
        }
        if self.at_op("#") {
            self.next();
            if self.at_op("{") {
                return Err(Refusal::new("4001", "maps not supported".to_string()));
            }
            return Err(Refusal::new("4002", "records not supported".to_string()));
        }
        if self.at_op("?") {
            return Err(Refusal::new("4012", "macros not supported".to_string()));
        }
        Err(Refusal::new(
            "4012",
            format!("bad expression {} (line {})", tok_val_repr(&t), t.line),
        ))
    }

    pub fn parse_call_args(&mut self) -> Result<Vec<Node>, Refusal> {
        self.eat_op("(")?;
        let mut args = Vec::new();
        if !self.at_op(")") {
            args.push(self.parse_expr(0)?);
            while self.at_op(",") {
                self.next();
                args.push(self.parse_expr(0)?);
            }
        }
        self.eat_op(")")?;
        Ok(args)
    }

    pub fn parse_list_expr(&mut self) -> Result<Node, Refusal> {
        self.eat_op("[")?;
        if self.at_op("]") {
            self.next();
            return Ok(Node::List { items: Vec::new(), tail: None });
        }
        let first = self.parse_expr(0)?;
        if self.at_op("||") {
            self.next();
            let mut gens: Vec<(Option<Node>, Node)> = Vec::new();
            loop {
                let save = self.i;
                let pat = match self.parse_pattern() {
                    Ok(p) => Some(p),
                    Err(_) => {
                        self.i = save;
                        None
                    }
                };
                if pat.is_some() && self.at_op("<-") {
                    self.next();
                    let src = self.parse_expr(0)?;
                    gens.push((pat, src));
                } else {
                    self.i = save;
                    gens.push((None, self.parse_expr(0)?));
                }
                if self.at_op(",") {
                    self.next();
                    continue;
                }
                break;
            }
            self.eat_op("]")?;
            return Ok(Node::Comp { expr: Box::new(first), gens });
        }
        let mut items = vec![first];
        let mut tail = None;
        while self.at_op(",") {
            self.next();
            items.push(self.parse_expr(0)?);
        }
        if self.at_op("|") {
            self.next();
            tail = Some(Box::new(self.parse_expr(0)?));
        }
        self.eat_op("]")?;
        Ok(Node::List { items, tail })
    }

    pub fn parse_bin_expr(&mut self) -> Result<Node, Refusal> {
        self.eat_op("<<")?;
        let mut segs = Vec::new();
        if !self.at_op(">>") {
            segs.push(self.parse_bin_seg(false)?);
            while self.at_op(",") {
                self.next();
                segs.push(self.parse_bin_seg(false)?);
            }
        }
        self.eat_op(">>")?;
        Ok(Node::Bin { segs })
    }

    pub fn parse_case(&mut self) -> Result<Node, Refusal> {
        let e = self.parse_expr(0)?;
        self.eat_atom("of")?;
        let mut clauses = vec![self.parse_clause_body()?];
        while self.at_op(";") {
            self.next();
            clauses.push(self.parse_clause_body()?);
        }
        self.eat_atom("end")?;
        Ok(Node::Case { expr: Box::new(e), clauses })
    }

    pub fn parse_receive(&mut self) -> Result<Node, Refusal> {
        let mut clauses = vec![self.parse_clause_body()?];
        while self.at_op(";") {
            self.next();
            clauses.push(self.parse_clause_body()?);
        }
        // G5: `receive ... after Timeout -> Body end`. The timeout
        // shape is validated by the emitter (Int literal >= 0 or
        // the `infinity` atom; anything else is refused 3003).
        let after = if self.at_atom("after") {
            self.next();
            let timeout = self.parse_expr(0)?;
            self.eat_op("->")?;
            let body = self.parse_body(&["end"])?;
            Some(Box::new(esa_ast::ReceiveAfter { timeout, body }))
        } else {
            None
        };
        self.eat_atom("end")?;
        Ok(Node::Receive { clauses, after })
    }

    pub fn parse_try(&mut self) -> Result<Node, Refusal> {
        let body = self.parse_body(&["catch", "of", "end"])?;
        if self.at_atom("of") {
            return Err(Refusal::new("4006", "try..of not supported".to_string()));
        }
        self.eat_atom("catch")?;
        let cls = self.next();
        if cls.kind != TokKind::Atom || cls.as_str() != "error" {
            return Err(Refusal::new(
                "4006",
                "only catch error:badarith supported".to_string(),
            ));
        }
        self.eat_op(":")?;
        let reason = self.next();
        if reason.kind != TokKind::Atom || reason.as_str() != "badarith" {
            return Err(Refusal::new(
                "4006",
                "only catch error:badarith supported".to_string(),
            ));
        }
        self.eat_op("->")?;
        let cbody = self.parse_body(&["end"])?;
        self.eat_atom("end")?;
        Ok(Node::Try { body, catch_body: cbody })
    }

    pub fn parse_fun(&mut self) -> Result<Node, Refusal> {
        if self.peek(0).kind == TokKind::Atom {
            let name = self.next();
            self.eat_op("/")?;
            let ar = self.next();
            return Ok(Node::FunRef {
                name: name.as_str().to_string(),
                arity: ar.as_int(),
            });
        }
        self.eat_op("(")?;
        let mut params = Vec::new();
        if !self.at_op(")") {
            params.push(self.parse_pattern()?);
            while self.at_op(",") {
                self.next();
                params.push(self.parse_pattern()?);
            }
        }
        self.eat_op(")")?;
        self.eat_op("->")?;
        let body = self.parse_body(&["end"])?;
        self.eat_atom("end")?;
        Ok(Node::Fun { params, body })
    }
}
