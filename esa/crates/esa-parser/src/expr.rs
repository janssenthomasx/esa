//! Expression parsing (mirrors Python Parser.parse_expr and friends).
use crate::{tok_val_repr, Parser};
use esa_ast::closed_list::{
    closed_integer_literal_list, MAX_CLOSED_INTEGER_LIST_ITEMS as MAX_SUBTRACTION_LIST_ITEMS,
    MAX_CLOSED_INTEGER_LIST_NODES as MAX_SUBTRACTION_PROOF_NODES,
};
use crate::guarded_if::{
    normalize_integer_if_guards, too_many_if_alternative_tests, MAX_IF_GUARD_ALTERNATIVES,
};
use esa_ast::{CaseClause, Node, Refusal};
use esa_lexer::TokKind;

const MAX_BNOT_ARITHMETIC_NODES: usize = 64;
const MAX_BAND_ARITHMETIC_NODES: usize = 64;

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
        "+" | "-" | "xor" => 8,
        "*" | "/" | "div" | "rem" | "band" => 9,
        "=:= " => 6,
        _ => return None,
    })
}

/// Prove a closed, effect-free integer tree without running the general
/// evaluator. Every intermediate must fit the supported integer carrier.
fn checked_closed_integer(node: &Node) -> Option<Result<i64, ()>> {
    let mut remaining = usize::MAX;
    checked_closed_integer_with_budget(node, &mut remaining)
}

fn checked_closed_integer_with_budget(node: &Node, remaining: &mut usize) -> Option<Result<i64, ()>> {
    *remaining = (*remaining).checked_sub(1)?;
    match node {
        Node::Int(n) => Some(Ok(*n)),
        Node::UnOp { op, e } if op == "-" => {
            Some(checked_closed_integer_with_budget(e, remaining)?.and_then(|n| n.checked_neg().ok_or(())))
        }
        Node::BinOp { op, l, r } => {
            let checked: fn(i64, i64) -> Option<i64> = match op.as_str() {
                "+" => i64::checked_add,
                "-" => i64::checked_sub,
                "*" => i64::checked_mul,
                _ => return None,
            };
            let l = checked_closed_integer_with_budget(l, remaining)?;
            let r = checked_closed_integer_with_budget(r, remaining)?;
            Some(l.and_then(|l| r.and_then(|r| checked(l, r).ok_or(()))))
        }
        _ => None,
    }
}

// Band itself admits only settled scalar nodes, recursively admitted
// band nodes, or a checked closed arithmetic operand. A variable's
// source integer class will still be proved by the lowerer.
fn normalize_band_operand(node: Node, remaining: &mut usize) -> Result<Node, Refusal> {
    match &node {
        Node::Int(_) | Node::Var(_) => return Ok(node),
        Node::BinOp { op, .. } if op == "band" => return Ok(node),
        _ => {}
    }
    match checked_closed_integer_with_budget(&node, remaining) {
        Some(Ok(n)) if n != i64::MIN => Ok(Node::Int(n)),
        _ => Err(Refusal::new(
            "4012", "band operands must be settled integers or bounded closed integer arithmetic".to_string(),
        )),
    }
}

// Fold only closed, proper flat integer lists. The operands cannot
// refer to variables, evaluate calls, or depend on a carrier layout.
fn closed_integer_list(node: &Node, remaining: &mut usize) -> Option<Vec<i64>> {
    match node {
        Node::List { .. } => closed_integer_literal_list(node, remaining),
        Node::BinOp { op, l, r } if op == "++" => {
            *remaining = (*remaining).checked_sub(1)?;
            let mut left = closed_integer_list(l, remaining)?;
            let right = closed_integer_list(r, remaining)?;
            if right.len() > MAX_SUBTRACTION_LIST_ITEMS - left.len() {
                return None;
            }
            left.extend(right);
            Some(left)
        }
        _ => None,
    }
}

fn subtract_closed_integer_lists(left: &Node, right: &Node) -> Option<Node> {
    // Both operands share the allowance; empty ++ branches and list
    // tails still cost proof work.
    let mut remaining = MAX_SUBTRACTION_PROOF_NODES;
    let mut remainder = closed_integer_list(left, &mut remaining)?;
    for item in closed_integer_list(right, &mut remaining)? {
        if let Some(index) = remainder.iter().position(|n| *n == item) {
            // Remove at most one occurrence and keep every survivor in
            // its original position relative to the other survivors.
            remainder.remove(index);
        }
    }
    Some(Node::List { items: remainder.into_iter().map(Node::Int).collect(), tail: None })
}

/// Each piece starts at an operator of this chain, followed by its next
/// unary operand. An operand's parenthesized or delimited subexpressions
/// have already been parsed separately and are never flattened here.
type InfixTail = std::iter::Peekable<std::vec::IntoIter<(String, i64, Node)>>;

fn bind_infix(
    mut lhs: Node, tail: &mut InfixTail, minprec: i64, mixed_boolean: bool,
) -> Result<Node, Refusal> {
    while let Some((op, legacy, _)) = tail.peek() {
        let prec = if mixed_boolean {
            match op.as_str() {
                "and" => 9,
                "or" | "xor" => 8,
                _ => *legacy,
            }
        } else {
            *legacy
        };
        if prec < minprec {
            break;
        }
        let (op, _, rhs) = tail.next().unwrap();
        // ++ and -- share a right-associative precedence band.
        // Strict Boolean operators use the usual left-associative rule.
        let rhs_min = if matches!(op.as_str(), "++" | "--") { prec } else { prec + 1 };
        let mut rhs = bind_infix(rhs, tail, rhs_min, mixed_boolean)?;
        if op == "band" {
            let mut remaining = MAX_BAND_ARITHMETIC_NODES;
            lhs = normalize_band_operand(lhs, &mut remaining)?;
            rhs = normalize_band_operand(rhs, &mut remaining)?;
        }
        if op == "--" {
            if let Some(reduced) = subtract_closed_integer_lists(&lhs, &rhs) {
                lhs = reduced;
                continue;
            }
        }
        lhs = if op == "!" {
            Node::Send { to: Box::new(lhs), msg: Box::new(rhs) }
        } else {
            Node::BinOp { op, l: Box::new(lhs), r: Box::new(rhs) }
        };
    }
    Ok(lhs)
}

impl Parser {
    pub fn parse_expr(&mut self, minprec: i64) -> Result<Node, Refusal> {
        let first = self.parse_unary()?;
        let mut chain = Vec::new();
        loop {
            let t = self.peek(0);
            if !matches!(t.kind, TokKind::Op | TokKind::Atom)
                || (t.kind == TokKind::Atom && matches!(t.as_str(), "xor" | "band"))
            {
                break;
            }
            let Some(prec) = binprec(t.as_str()) else { break; };
            if prec < minprec {
                break;
            }
            if t.as_str() == "band" && self.in_guard {
                return Err(Refusal::new(
                    "4012", "integer band in guards is outside the proven subset".to_string(),
                ));
            }
            self.next();
            chain.push((t.as_str().to_string(), prec, self.parse_unary()?));
        }
        if chain.iter().any(|(op, _, _)| op == "band")
            && chain.iter().any(|(op, _, _)| matches!(op.as_str(), "and" | "or" | "xor"))
        {
            // Do not infer the grouping of the older strict Boolean
            // precedence table across this new integer operator.
            return Err(Refusal::new(
                "4012", "parenthesize band when mixing it with strict Boolean operators".to_string(),
            ));
        }
        let mixed_boolean = chain.iter().any(|(op, _, _)| op == "xor")
            && chain.iter().any(|(op, _, _)| matches!(op.as_str(), "and" | "or"));
        if mixed_boolean && (self.in_guard || !chain.iter().all(|(op, _, _)|
            matches!(op.as_str(), "and" | "or" | "xor")))
        {
            // Do not fold short-circuit (whose RHS may be non-Boolean),
            // other precedence bands, or guards into the value-only change.
            return Err(Refusal::new(
                "4012", "parenthesize xor when mixing it with and/or".to_string(),
            ));
        }
        // Group only after seeing the whole chain. Every operand is parsed
        // once; the old precedence table is used for all other chains.
        bind_infix(first, &mut chain.into_iter().peekable(), minprec, mixed_boolean)
    }

    pub fn parse_unary(&mut self) -> Result<Node, Refusal> {
        if self.at_op("bnot") {
            if self.in_guard {
                return Err(Refusal::new(
                    "4012", "integer bnot in guards is outside the proven subset".to_string(),
                ));
            }
            self.next();
            let operand = self.parse_unary()?;
            // Only closed, checked integer arithmetic may become an
            // immediate operand. Never materialize a new MIN literal.
            let mut remaining = MAX_BNOT_ARITHMETIC_NODES;
            let operand = match checked_closed_integer_with_budget(&operand, &mut remaining) {
                Some(Ok(n)) if n != i64::MIN => Node::Int(n),
                Some(_) => return Err(Refusal::new(
                    "4012", "closed bnot operand is outside the supported integer literal range".to_string(),
                )),
                None => operand,
            };
            return Ok(Node::UnOp { op: "bnot".to_string(), e: Box::new(operand) });
        }
        if self.at_op("+") {
            self.next();
            let operand = self.parse_unary()?;
            return Ok(match operand {
                // Numeric literals need no validation or target operation.
                // Retain the original float, including its zero sign.
                Node::Int(_) => operand,
                Node::Float(f) if f.is_finite() => operand,
                _ => match checked_closed_integer(&operand) {
                    Some(Ok(n)) if n != i64::MIN => Node::Int(n),
                    // Do not introduce an i64::MIN literal: the older
                    // literal negation and target spelling cannot be
                    // assumed to handle that newly materialized literal.
                    Some(_) => return Err(Refusal::new(
                        "4012", "closed unary plus is outside the supported integer literal range".to_string(),
                    )),
                    None => Node::UnOp { op: "+".to_string(), e: Box::new(operand) },
                },
            });
        }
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
        // G13 (K2): a map update postfix `M#{...}` binds at primary
        // level (tighter than any binary operator).
        // G14 (C3): a record postfix `P#person.name` /
        // `P#person{...}` binds at the same level, after the map
        // postfix (the two are distinguished by what follows `#`).
        let base = self.parse_primary()?;
        let base = self.parse_map_update_postfix(base)?;
        self.parse_record_postfix(base)
    }

    /// G13 (K2): `#{K => V, ...}` literal desugars to
    /// `maps:from_list([{K, V}, ...])`. A `:=` entry is a pattern /
    /// update shape, refused 4012 (literals use `=>`).
    pub fn parse_map_literal(&mut self) -> Result<Node, Refusal> {
        // The `#` was consumed by the caller; current token is `{`.
        self.eat_op("{")?;
        let mut pairs: Vec<Node> = Vec::new();
        if !self.at_op("}") {
            loop {
                let k = self.parse_expr(0)?;
                if self.at_op(":=") {
                    return Err(Refusal::new(
                        "4012",
                        "map literal uses K => V, not K := V".to_string(),
                    ));
                }
                self.eat_op("=>")?;
                let v = self.parse_expr(0)?;
                pairs.push(Node::Tuple(vec![k, v]));
                if self.at_op(",") {
                    self.next();
                    continue;
                }
                break;
            }
        }
        self.eat_op("}")?;
        Ok(Node::Call {
            module: Some("maps".to_string()),
            name: "from_list".to_string(),
            args: vec![Node::List { items: pairs, tail: None }],
        })
    }

    /// G13 (K2): `M#{K := V, ...}` / `M#{K => V, ...}` postfix
    /// update desugars to nested maps:update/3 (`:=`, the key must
    /// already exist) and maps:put/3 (`=>`, insert or replace) calls,
    /// applied left to right (later entries win for a repeated key).
    pub fn parse_map_update_postfix(&mut self, base: Node) -> Result<Node, Refusal> {
        let mut out = base;
        while self.at_op("#")
            && self.peek(1).kind == TokKind::Op
            && self.peek(1).as_str() == "{"
        {
            self.next();
            self.eat_op("{")?;
            if !self.at_op("}") {
                loop {
                    let k = self.parse_expr(0)?;
                    let fname = if self.at_op(":=") {
                        self.next();
                        "update"
                    } else if self.at_op("=>") {
                        self.next();
                        "put"
                    } else {
                        return Err(Refusal::new(
                            "4012",
                            "map update entry needs K := V or K => V".to_string(),
                        ));
                    };
                    let v = self.parse_expr(0)?;
                    out = Node::Call {
                        module: Some("maps".to_string()),
                        name: fname.to_string(),
                        args: vec![k, v, out],
                    };
                    if self.at_op(",") {
                        self.next();
                        continue;
                    }
                    break;
                }
            }
            self.eat_op("}")?;
        }
        Ok(out)
    }

    /// G14 (C3): record construction `#person{f = V, ...}`
    /// desugars to the tuple `{person, V1, V2, ...}` in definition
    /// order (omitted fields take their default, else the
    /// `undefined` atom). Unknown record/field, or a repeated
    /// field, is 4002. The current token is the record name atom
    /// (the `#` was consumed by the caller).
    pub fn parse_record_literal(&mut self) -> Result<Node, Refusal> {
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
                let v = self.parse_expr(0)?;
                given.push((fname, v));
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
                Some((_, v)) => items.push(v.clone()),
                None => match &rf.default {
                    Some(d) => items.push(d.clone()),
                    None => items.push(Node::Atom("undefined".to_string())),
                },
            }
        }
        Ok(Node::Tuple(items))
    }

    /// G14 (C3): record field access `P#person.name` desugars to
    /// `erlang:element(N, P)` (N = field index + 2, 1-based with
    /// the tag at 1); record update `P#person{f = V, ...}`
    /// desugars to the tuple `{person, ...}` with `element/2` for
    /// unchanged fields. Unknown record/field is 4002. A non-variable
    /// base is re-evaluated once per unchanged field (pure
    /// functions only in this subset — same value, wasted work).
    pub fn parse_record_postfix(&mut self, base: Node) -> Result<Node, Refusal> {
        let mut out = base;
        while self.at_op("#") && self.peek(1).kind == TokKind::Atom {
            self.next();
            let name = self.next().as_str().to_string();
            let def = self.record_def(&name).ok_or_else(|| {
                Refusal::new("4002", format!("unknown record {}", name))
            })?.clone();
            if self.at_op("{") {
                self.next();
                let mut given: Vec<(String, Node)> = Vec::new();
                if !self.at_op("}") {
                    loop {
                        let f = self.next();
                        if f.kind != TokKind::Atom {
                            return Err(Refusal::new(
                                "4002",
                                format!(
                                    "record field name must be an atom (line {})",
                                    f.line
                                ),
                            ));
                        }
                        let fname = f.as_str().to_string();
                        if !def.fields.iter().any(|rf| rf.name == fname) {
                            return Err(Refusal::new(
                                "4002",
                                format!(
                                    "unknown field {} in record {}",
                                    fname, name
                                ),
                            ));
                        }
                        if given.iter().any(|(n, _)| n == &fname) {
                            return Err(Refusal::new(
                                "4002",
                                format!(
                                    "repeated field {} in record {}",
                                    fname, name
                                ),
                            ));
                        }
                        self.eat_op("=")?;
                        let v = self.parse_expr(0)?;
                        given.push((fname, v));
                        if self.at_op(",") {
                            self.next();
                            continue;
                        }
                        break;
                    }
                }
                self.eat_op("}")?;
                let mut items: Vec<Node> = vec![Node::Atom(name)];
                for (i, rf) in def.fields.iter().enumerate() {
                    match given.iter().find(|(n, _)| n == &rf.name) {
                        Some((_, v)) => items.push(v.clone()),
                        None => items.push(Node::Call {
                            module: Some("erlang".to_string()),
                            name: "element".to_string(),
                            args: vec![
                                Node::Int(i as i64 + 2),
                                out.clone(),
                            ],
                        }),
                    }
                }
                out = Node::Tuple(items);
            } else if self.at_op(".") {
                self.next();
                let f = self.next();
                if f.kind != TokKind::Atom {
                    return Err(Refusal::new(
                        "4002",
                        format!("record field name must be an atom (line {})", f.line),
                    ));
                }
                let fname = f.as_str().to_string();
                let idx = def
                    .fields
                    .iter()
                    .position(|rf| rf.name == fname)
                    .ok_or_else(|| {
                        Refusal::new(
                            "4002",
                            format!("unknown field {} in record {}", fname, name),
                        )
                    })?;
                out = Node::Call {
                    module: Some("erlang".to_string()),
                    name: "element".to_string(),
                    args: vec![Node::Int(idx as i64 + 2), out],
                };
            } else {
                return Err(Refusal::new(
                    "4002",
                    "record access needs #Name.field or #Name{...}".to_string(),
                ));
            }
        }
        Ok(out)
    }

    pub fn parse_primary(&mut self) -> Result<Node, Refusal> {
        if self.at_op("if") {
            self.next();
            return self.parse_integer_if();
        }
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
                // G13 (C7): calling a fun variable, e.g. F(2).
                let args = self.parse_call_args()?;
                return Ok(Node::Call {
                    module: None,
                    name: t.as_str().to_string(),
                    args,
                });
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
                // G13 (K2): a map literal `#{K => V, ...}` desugars
                // to maps:from_list/1.
                return self.parse_map_literal();
            }
            if self.peek(0).kind == TokKind::Atom {
                // G14 (C3): a record construction `#person{...}`.
                return self.parse_record_literal();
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

    fn parse_if_guard_groups(&mut self) -> Result<Vec<Vec<Node>>, Refusal> {
        let saved = std::mem::replace(&mut self.in_guard, true);
        let result = (|| {
            let mut groups = vec![self.parse_guard_conjunction()?];
            // Semicolons *here* are before the arrow and separate
            // alternative guards. Semicolons after a body are still
            // consumed by parse_integer_if as clause separators.
            while self.at_op(";") {
                if groups.len() == MAX_IF_GUARD_ALTERNATIVES {
                    return Err(too_many_if_alternative_tests());
                }
                self.next();
                groups.push(self.parse_guard_conjunction()?);
            }
            Ok(groups)
        })();
        self.in_guard = saved;
        result
    }

    fn parse_integer_if(&mut self) -> Result<Node, Refusal> {
        if self.in_guard {
            return Err(Refusal::new("4008", "if is not a guard expression".into()));
        }
        let mut clauses = Vec::new();
        loop {
            let groups = self.parse_if_guard_groups()?;
            let fallback = matches!(groups.as_slice(), [group]
                if matches!(group.as_slice(), [Node::Atom(atom)] if atom == "true"));
            let guard = if fallback { None } else { Some(normalize_integer_if_guards(groups)?) };
            self.eat_op("->")?;
            let body = self.parse_body(&[";", "end"])?;
            // A variable result is only a candidate here. Lowering
            // must prove an already-settled I64 after the branch prefix.
            // A print-only candidate has no escaping binding and is
            // admitted later only as a discarded outer main statement.
            if !matches!(body.last(), Some(Node::Int(_) | Node::Var(_)))
                && !esa_ast::guarded_if::integer_if_print_body(&body)
            {
                return Err(Refusal::new("4008", "if branches require an integer literal or proven local result".into()));
            }
            let has_next = self.at_op(";");
            if fallback != !has_next || (fallback && clauses.is_empty()) {
                return Err(Refusal::new("4008", "if requires comparison clauses and a final true fallback".into()));
            }
            clauses.push(CaseClause {
                from_if: true,
                integer_case_guards: false,
                pat: Node::Var("_".into()),
                guard,
                body,
            });
            if !has_next {
                self.eat_atom("end")?;
                break;
            }
            self.next();
        }
        Ok(Node::Case { expr: Box::new(Node::Atom("true".into())), clauses })
    }

    pub fn parse_case(&mut self) -> Result<Node, Refusal> {
        let e = self.parse_expr(0)?;
        self.eat_atom("of")?;
        let mut clauses = vec![self.parse_case_or_receive_clause(true)?];
        while self.at_op(";") {
            self.next();
            clauses.push(self.parse_case_or_receive_clause(true)?);
        }
        self.eat_atom("end")?;
        if clauses.iter().any(|cl| cl.integer_case_guards) {
            // All guarded neighbors use the same exact integer
            // proof. An unmarked single group remains a comma
            // sequence, not a user-written Boolean join.
            for cl in &mut clauses {
                if !cl.integer_case_guards && cl.guard.iter().flatten().any(|guard|
                    esa_ast::guarded_if::integer_if_test(guard).is_none())
                {
                    return Err(Refusal::new(
                        "4008", "case guard alternatives require simple neighboring comparisons".into(),
                    ));
                }
                cl.integer_case_guards = true;
            }
        }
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
        // G13 (C8): `try Body of Pat -> ... ; ... catch ... end`.
        // The of-clauses match the body value; a DivZero inside an
        // of-body falls through to the catch (evaluator), and no
        // matching clause panics at runtime (emitter).
        let mut of_clauses = Vec::new();
        if self.at_atom("of") {
            self.next();
            of_clauses.push(self.parse_try_of_clause()?);
            while self.at_op(";") {
                self.next();
                of_clauses.push(self.parse_try_of_clause()?);
            }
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
        Ok(Node::Try {
            body,
            of_clauses,
            catch_body: cbody,
        })
    }

    /// An of-clause of try..of: like parse_clause_body, but the last
    /// clause body ends at `catch` (not only `;`/`end`).
    fn parse_try_of_clause(&mut self) -> Result<esa_ast::CaseClause, Refusal> {
        let pat = self.parse_pattern()?;
        let mut guard = None;
        if self.at_atom("when") {
            self.next();
            guard = Some(self.parse_guard()?);
        }
        self.eat_op("->")?;
        let body = self.parse_body(&[";", "catch", "end"])?;
        Ok(CaseClause { from_if: false, integer_case_guards: false, pat, guard, body })
    }

    pub fn parse_fun(&mut self) -> Result<Node, Refusal> {
        if self.peek(0).kind == TokKind::Atom {
            // G13 (C7): `fun Mod:Fun/Arity` (remote capture).
            // Desugar to `fun(X1, ..., XN) -> Mod:Fun(X1, ..., XN)
            // end` — the remote call is then lowered by the
            // ordinary BIF/remote machinery when applied.
            if self.peek(1).kind == TokKind::Op && self.peek(1).as_str() == ":" {
                let module = self.next().as_str().to_string();
                self.eat_op(":")?;
                let fname = self.next();
                if fname.kind != TokKind::Atom {
                    return Err(Refusal::new(
                        "4007",
                        "remote fun capture needs Mod:Fun/Arity".to_string(),
                    ));
                }
                let fname = fname.as_str().to_string();
                self.eat_op("/")?;
                let ar = self.next();
                let arity = ar.as_int() as usize;
                let params: Vec<Node> = (1..=arity)
                    .map(|i| Node::Var(format!("F{}", i)))
                    .collect();
                let body = vec![Node::Call {
                    module: Some(module),
                    name: fname,
                    args: params.clone(),
                }];
                return Ok(Node::Fun { params, body });
            }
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


#[cfg(test)]
mod checked_unary_plus_tests {
    use super::*;

    fn bin(op: &str, l: Node, r: Node) -> Node {
        Node::BinOp { op: op.into(), l: Box::new(l), r: Box::new(r) }
    }

    #[test]
    fn closed_integer_proof_checks_each_intermediate_and_excludes_other_kinds() {
        let small = bin("-", bin("*", Node::Int(2), Node::Int(4)), Node::Int(1));
        assert_eq!(checked_closed_integer(&small), Some(Ok(7)));
        // The final result would fit; the intermediate still does not.
        let wide = bin("-", bin("+", Node::Int(i64::MAX), Node::Int(1)), Node::Int(1));
        assert_eq!(checked_closed_integer(&wide), Some(Err(())));
        let minimum = bin("-", Node::Int(-i64::MAX), Node::Int(1));
        let negated = Node::UnOp { op: "-".into(), e: Box::new(minimum) };
        assert_eq!(checked_closed_integer(&negated), Some(Err(())));
        for invalid in [
            bin("/", Node::Int(2), Node::Int(1)),
            bin("+", Node::Float(1.0), Node::Int(1)),
            bin("+", Node::Var("N".into()), Node::Int(0)),
        ] {
            assert_eq!(checked_closed_integer(&invalid), None);
        }
    }
}


#[cfg(test)]
mod list_subtract_tests {
    use super::*;

    fn list(values: &[i64]) -> Node {
        Node::List { items: values.iter().copied().map(Node::Int).collect(), tail: None }
    }

    #[test]
    fn bounded_integer_subtraction_removes_first_only_and_preserves_order() {
        assert_eq!(subtract_closed_integer_lists(&list(&[2, 1, 2, 3, 1]), &list(&[2, 1, 8])),
                   Some(list(&[2, 3, 1])));
        assert_eq!(subtract_closed_integer_lists(&list(&[1, 1]), &list(&[1, 1, 1])), Some(list(&[])));
        assert_eq!(subtract_closed_integer_lists(&list(&[]), &list(&[1])), Some(list(&[])));
        assert_eq!(subtract_closed_integer_lists(&list(&[-3, 0]), &list(&[])), Some(list(&[-3, 0])));
    }

    fn concat(l: Node, r: Node) -> Node {
        Node::BinOp { op: "++".into(), l: Box::new(l), r: Box::new(r) }
    }

    #[test]
    fn proper_literal_cons_joins_the_existing_ordered_subtraction_proof() {
        let cons = |head: &[i64], tail: &[i64]| Node::List {
            items: head.iter().copied().map(Node::Int).collect(),
            tail: Some(Box::new(list(tail))),
        };
        let input = concat(cons(&[3, 1], &[3]), list(&[2, 3]));
        assert_eq!(
            subtract_closed_integer_lists(&input, &cons(&[3], &[3, 9])),
            Some(list(&[1, 2, 3])),
        );
        assert_eq!(subtract_closed_integer_lists(&cons(&[0; 8], &[1; 9]), &list(&[1])), None);
        assert_eq!(subtract_closed_integer_lists(&list(&[1]), &cons(&[0; 8], &[1; 9])), None);
    }

    #[test]
    fn closed_concatenation_checks_combined_size_before_subtraction() {
        let left = concat(list(&[1; 8]), list(&[2; 8]));
        assert_eq!(subtract_closed_integer_lists(&left, &concat(list(&[1; 8]), list(&[2; 8]))),
                   Some(list(&[])));
        let oversized = concat(list(&[1; 8]), list(&[2; 9]));
        // Even if the subtraction would shrink the result, the left
        // or right operand must fit after its own concatenation.
        assert_eq!(subtract_closed_integer_lists(&oversized, &list(&[2; 2])), None);
        assert_eq!(subtract_closed_integer_lists(&list(&[2; 2]), &oversized), None);
    }

    #[test]
    fn closed_concatenation_uses_a_shared_work_budget_even_for_empty_lists() {
        let within = (0..(MAX_SUBTRACTION_PROOF_NODES / 2 - 1))
            .fold(list(&[]), |tree, _| concat(tree, list(&[])));
        assert_eq!(subtract_closed_integer_lists(&within, &list(&[])), Some(list(&[])));
        assert_eq!(subtract_closed_integer_lists(&within, &concat(list(&[]), list(&[]))), None);
        let cons = Node::List { items: vec![Node::Int(1)], tail: Some(Box::new(list(&[]))) };
        assert_eq!(subtract_closed_integer_lists(&within, &cons), None);
    }

    #[test]
    fn list_subtraction_does_not_prove_aliases_mixed_tails_calls_or_larger_lists() {
        let valid = list(&[1, 2]);
        for unsupported in [
            Node::Var("L".into()),
            Node::List { items: vec![Node::Float(1.0)], tail: None },
            Node::List { items: vec![Node::Int(2)], tail: Some(Box::new(Node::Var("T".into()))) },
            Node::List { items: vec![Node::Int(2)], tail: Some(Box::new(Node::Atom("nonlist".into()))) },
            Node::List { items: vec![Node::Int(2)], tail: Some(Box::new(concat(list(&[1]), list(&[3])))) },
            Node::List { items: vec![Node::Call { module: None, name: "side".into(), args: vec![] }], tail: None },
            list(&[0; MAX_SUBTRACTION_LIST_ITEMS + 1]),
        ] {
            assert_eq!(subtract_closed_integer_lists(&valid, &unsupported), None);
            assert_eq!(subtract_closed_integer_lists(&unsupported, &valid), None);
        }
    }
}

#[cfg(test)]
mod xor_tests {
    use super::*;
    use esa_lexer::lex;

    fn expression(source: &str) -> Node {
        let mut parser = Parser::new(lex(source).unwrap());
        let node = parser.parse_expr(0).unwrap();
        assert!(parser.at_eof());
        node
    }

    #[test]
    fn xor_is_additive_left_associative_but_a_quoted_xor_is_an_atom() {
        let tokens = lex("xor 'xor'").unwrap();
        assert_eq!(tokens[0].kind, TokKind::Op);
        assert_eq!(tokens[1].kind, TokKind::Atom);
        assert!(matches!(expression("'xor'"), Node::Atom(name) if name == "xor"));

        for (text, parent) in [
            ("true xor false =:= true", "=:="),
            ("true xor false xor true", "xor"),
        ] {
            let Node::BinOp { op, l, r } = expression(text) else { panic!("{text}"); };
            assert_eq!(op, parent);
            assert!(matches!(*l, Node::BinOp { ref op, .. } if op == "xor"), "{text}");
            assert!(matches!(*r, Node::Atom(ref name) if name == "true"), "{text}");
        }
    }

    fn shape(node: &Node) -> String {
        match node {
            Node::BinOp { op, l, r } => format!("({} {op} {})", shape(l), shape(r)),
            Node::Atom(atom) => atom.clone(),
            _ => panic!("unexpected test operand"),
        }
    }

    #[test]
    fn mixed_boolean_value_bands_are_exact_and_delimiters_are_opaque() {
        for (source, expected) in [
            ("true or false xor true and false", "((true or false) xor (true and false))"),
            ("true xor false or true xor false", "(((true xor false) or true) xor false)"),
            ("true or (false xor true) and false", "(true or ((false xor true) and false))"),
            ("false andalso (true or false xor true)", "(false andalso ((true or false) xor true))"),
            ("(true xor false and true) orelse false", "((true xor (false and true)) orelse false)"),
        ] {
            assert_eq!(shape(&expression(source)), expected, "{source}");
        }
    }

    #[test]
    fn mixed_boolean_grouping_does_not_expand_guards_or_non_boolean_bands() {
        let tokens = lex("true or false xor true").unwrap();
        let mut parser = Parser::new(tokens);
        let err = parser.parse_guard().unwrap_err();
        assert!(err.msg.contains("parenthesize xor"));
        parser.i = 0;
        assert!(parser.parse_expr(0).is_ok());

        for source in ["true or false xor true =:= true", "true or false xor true orelse 7"] {
            let tokens = lex(source).unwrap();
            let err = Parser::new(tokens).parse_expr(0).unwrap_err();
            assert!(err.msg.contains("parenthesize xor"));
        }
    }
}

#[cfg(test)]
mod guarded_if_tests {
    use super::*;
    use esa_lexer::lex;

    #[test]
    fn if_translation_has_pure_integer_tests_and_a_real_default() {
        let mut parser = Parser::new(lex("if N >= 2, N < 5 -> 11; true -> 22 end").unwrap());
        let Node::Case { expr, clauses } = parser.parse_expr(0).unwrap() else { panic!("not a case"); };
        assert!(matches!(*expr, Node::Atom(name) if name == "true"));
        assert_eq!(clauses.len(), 2);
        assert!(clauses.iter().all(|cl| cl.from_if && matches!(&cl.pat, Node::Var(name) if name == "_")));
        assert_eq!(clauses[0].guard.as_ref().unwrap().len(), 2);
        assert!(clauses[1].guard.is_none());
        assert!(parser.at_eof());
    }

    #[test]
    fn if_print_arm_is_a_candidate_but_still_requires_exact_guards_and_final_true() {
        let parse = |source| Parser::new(lex(source).unwrap()).parse_expr(0);
        let Node::Case { clauses, .. } =
            parse("if N >= 2 -> io:format(\"n=~p~n\", [N]); true -> 0 end").unwrap()
        else { panic!("not a case"); };
        assert!(esa_ast::guarded_if::integer_if_print_body(&clauses[0].body));
        assert_eq!(clauses[1].body, vec![Node::Int(0)]);
        assert!(parse("if N >= 2 -> io:format(\"n~n\") end").is_err());
        assert!(parse("if is_integer(N) -> io:format(\"n~n\"); true -> 0 end").is_err());
    }
}

#[cfg(test)]
mod case_guard_alternatives_tests {
    use super::*;
    use esa_lexer::lex;

    #[test]
    fn case_guard_groups_join_conjunctions_before_the_next_alternative() {
        let source = "case N of X when X > 0, X < 4; X =:= 7 -> 1; Y when Y =:= 0 -> 2; _ -> 3 end";
        let Node::Case { clauses, .. } = Parser::new(lex(source).unwrap()).parse_expr(0).unwrap()
        else { panic!("not a case"); };
        assert_eq!(clauses.len(), 3);
        assert!(clauses.iter().all(|cl| cl.integer_case_guards && !cl.from_if));
        let Node::BinOp { op, l, r } = &clauses[0].guard.as_ref().unwrap()[0]
        else { panic!("not a group"); };
        assert_eq!(op, "orelse");
        assert!(matches!(&**l, Node::BinOp { op, .. } if op == "andalso"));
        assert!(matches!(&**r, Node::BinOp { op, .. } if op == "=:="));
        assert!(clauses[2].guard.is_none());
    }

    #[test]
    fn ordinary_unguarded_cases_and_other_guard_parser_do_not_pick_up_the_marker() {
        let source = "case N of X when X =:= 1 -> 1; _ -> 2 end";
        let Node::Case { clauses, .. } = Parser::new(lex(source).unwrap()).parse_expr(0).unwrap()
        else { panic!("not a case"); };
        assert!(clauses.iter().all(|cl| !cl.integer_case_guards));
        let err = Parser::new(lex("X =:= 1; X =:= 2").unwrap()).parse_guard().unwrap_err();
        assert_eq!(err.code, "4003");
    }
}

#[cfg(test)]
mod integer_complement_tests {
    use super::*;
    use esa_lexer::lex;

    fn expression(source: &str) -> Node {
        let mut parser = Parser::new(lex(source).unwrap());
        let node = parser.parse_expr(0).unwrap();
        assert!(parser.at_eof());
        node
    }

    #[test]
    fn bnot_is_a_unary_word_but_the_quoted_atom_stays_an_atom() {
        let token_kinds = lex("bnot 'bnot'").unwrap();
        assert_eq!(token_kinds[0].kind, TokKind::Op);
        assert_eq!(token_kinds[1].kind, TokKind::Atom);
        assert_eq!(expression("'bnot'"), Node::Atom("bnot".into()));

        let complement = |n| Node::UnOp { op: "bnot".into(), e: Box::new(Node::Int(n)) };
        assert_eq!(expression("bnot (2 + 3)"), complement(5));
        assert_eq!(expression("bnot 2 + 3"), Node::BinOp {
            op: "+".into(), l: Box::new(complement(2)), r: Box::new(Node::Int(3)),
        });
    }

    #[test]
    fn bnot_does_not_admit_guard_or_unproved_arithmetic() {
        let mut parser = Parser::new(lex("bnot X =:= 3").unwrap());
        let err = parser.parse_guard().unwrap_err();
        assert!(err.msg.contains("bnot in guards"));
        let Node::UnOp { e, .. } = expression("bnot (N + 1)") else { panic!("not unary"); };
        assert!(matches!(*e, Node::BinOp { .. }));
    }
}

#[cfg(test)]
mod integer_band_tests {
    use super::*;
    use esa_lexer::lex;

    fn expression(source: &str) -> Node {
        let mut parser = Parser::new(lex(source).unwrap());
        let node = parser.parse_expr(0).unwrap();
        assert!(parser.at_eof());
        node
    }

    #[test]
    fn band_is_left_associative_multiplicative_and_only_bare_spelling_is_an_operator() {
        let tokens = lex("band 'band'").unwrap();
        assert_eq!(tokens[0].kind, TokKind::Op);
        assert_eq!(tokens[1].kind, TokKind::Atom);
        assert_eq!(expression("'band'"), Node::Atom("band".into()));
        let bin = |op: &str, l, r| Node::BinOp { op: op.into(), l: Box::new(l), r: Box::new(r) };
        let i = Node::Int;
        assert_eq!(expression("7 + 5 band 3"), bin("+", i(7), bin("band", i(5), i(3))));
        assert_eq!(expression("(7 + 5) band 3"), bin("band", i(12), i(3)));
        assert_eq!(expression("5 band 3 * 2"), bin("*", bin("band", i(5), i(3)), i(2)));
        assert_eq!(expression("5 * 3 band 2"), bin("band", i(15), i(2)));
        assert_eq!(expression("7 band 5 band 3"), bin("band", bin("band", i(7), i(5)), i(3)));
    }

    #[test]
    fn band_preserves_old_guard_and_unproved_operand_boundaries() {
        let mut parser = Parser::new(lex("N band 1 =:= 1").unwrap());
        assert!(parser.parse_guard().unwrap_err().msg.contains("band in guards"));
        for (text, needle) in [
            ("(N + 1) band 1", "bounded closed integer arithmetic"),
            ("observe(0) band 1", "settled integers"),
            ("5 band 3 =/= true and false", "parenthesize band"),
        ] {
            let mut parser = Parser::new(lex(text).unwrap());
            assert!(parser.parse_expr(0).unwrap_err().msg.contains(needle), "{text}");
        }
    }
}
