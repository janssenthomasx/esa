//! Lexer for the Erlang subset (mirrors Python lex()).
use esa_ast::Refusal;

#[derive(Debug, Clone, PartialEq)]
pub enum TokKind {
    Int,
    Float,
    Str,
    Atom,
    Var,
    Op,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokVal {
    Int(i64),
    Float(f64),
    Text(String),
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tok {
    pub kind: TokKind,
    pub val: TokVal,
    pub line: usize,
}

impl Tok {
    pub fn as_str(&self) -> &str {
        match &self.val {
            TokVal::Text(s) => s,
            _ => panic!("token value is not text"),
        }
    }
    pub fn as_int(&self) -> i64 {
        match &self.val {
            TokVal::Int(i) => *i,
            _ => panic!("token value is not an int"),
        }
    }
    pub fn as_float(&self) -> f64 {
        match &self.val {
            TokVal::Float(f) => *f,
            _ => panic!("token value is not a float"),
        }
    }
}

const MULTI_OPS: [&str; 15] = [
    "->", "<-", "||", "=>", ":=", "=<", ">=", "==", "/=", "=:=", "=/=", "++", "--", "<<",
    ">>",
];

fn is_single_op(c: char) -> bool {
    "()[]{},;.:|+-*/=<>!#?".contains(c)
}

/// Mirror Python lex(): returns tokens plus a trailing EOF token.
pub fn lex(src: &str) -> Result<Vec<Tok>, Refusal> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks: Vec<Tok> = Vec::new();
    let mut i = 0usize;
    let n = chars.len();
    let mut line = 1usize;
    while i < n {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c == ' ' || c == '\t' || c == '\r' {
            i += 1;
            continue;
        }
        if c == '%' {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '"' {
            let mut j = i + 1;
            let mut buf = String::new();
            while j < n && chars[j] != '"' {
                if chars[j] == '\\' && j + 1 < n {
                    let e = chars[j + 1];
                    let rep = match e {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        '"' => '"',
                        '\\' => '\\',
                        '0' => '\0',
                        other => other,
                    };
                    buf.push(rep);
                    j += 2;
                } else {
                    buf.push(chars[j]);
                    j += 1;
                }
            }
            if j >= n {
                return Err(Refusal::new(
                    "4012",
                    format!("unterminated string (line {})", line),
                ));
            }
            toks.push(Tok { kind: TokKind::Str, val: TokVal::Text(buf), line });
            i = j + 1;
            continue;
        }
        if c == '\'' {
            let mut j = i + 1;
            let mut buf = String::new();
            while j < n && chars[j] != '\'' {
                if chars[j] == '\\' && j + 1 < n {
                    buf.push(chars[j + 1]);
                    j += 2;
                } else {
                    buf.push(chars[j]);
                    j += 1;
                }
            }
            if j >= n {
                return Err(Refusal::new(
                    "4012",
                    format!("unterminated quoted atom (line {})", line),
                ));
            }
            toks.push(Tok { kind: TokKind::Atom, val: TokVal::Text(buf), line });
            i = j + 1;
            continue;
        }
        if c.is_ascii_digit() {
            let mut j = i;
            while j < n && (chars[j].is_ascii_digit() || chars[j] == '_') {
                j += 1;
            }
            let mut isfloat = false;
            if j < n && chars[j] == '.' && j + 1 < n && chars[j + 1].is_ascii_digit() {
                isfloat = true;
                j += 1;
                while j < n && chars[j].is_ascii_digit() {
                    j += 1;
                }
            }
            if j < n && (chars[j] == 'e' || chars[j] == 'E') {
                let mut k = j + 1;
                if k < n && (chars[k] == '+' || chars[k] == '-') {
                    k += 1;
                }
                if k < n && chars[k].is_ascii_digit() {
                    isfloat = true;
                    j = k;
                    while j < n && chars[j].is_ascii_digit() {
                        j += 1;
                    }
                }
            }
            let txt: String = chars[i..j].iter().filter(|c| **c != '_').collect();
            if isfloat {
                let v: f64 = txt.parse().map_err(|_| {
                    Refusal::new("4012", format!("bad float literal {}", txt))
                })?;
                toks.push(Tok { kind: TokKind::Float, val: TokVal::Float(v), line });
            } else {
                let v: i64 = txt.parse().map_err(|_| {
                    Refusal::new("4012", format!("bad int literal {}", txt))
                })?;
                toks.push(Tok { kind: TokKind::Int, val: TokVal::Int(v), line });
            }
            i = j;
            continue;
        }
        if c.is_ascii_lowercase() || c == '@' {
            let mut j = i;
            while j < n && (chars[j].is_ascii_alphanumeric() || chars[j] == '_' || chars[j] == '@')
            {
                j += 1;
            }
            let s: String = chars[i..j].iter().collect();
            // These bare words are reserved; quoted spellings stay atoms.
            let kind = if matches!(s.as_str(), "xor" | "if" | "bnot" | "band") { TokKind::Op } else { TokKind::Atom };
            toks.push(Tok { kind, val: TokVal::Text(s), line });
            i = j;
            continue;
        }
        if c.is_ascii_uppercase() || c == '_' {
            let mut j = i;
            while j < n && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            let s: String = chars[i..j].iter().collect();
            toks.push(Tok { kind: TokKind::Var, val: TokVal::Text(s), line });
            i = j;
            continue;
        }
        let mut matched = false;
        for op in MULTI_OPS {
            if i + op.len() <= n {
                let s: String = chars[i..i + op.len()].iter().collect();
                if s == op {
                    toks.push(Tok { kind: TokKind::Op, val: TokVal::Text(op.to_string()), line });
                    i += op.len();
                    matched = true;
                    break;
                }
            }
        }
        if matched {
            continue;
        }
        if is_single_op(c) {
            toks.push(Tok { kind: TokKind::Op, val: TokVal::Text(c.to_string()), line });
            i += 1;
            continue;
        }
        return Err(Refusal::new(
            "4012",
            format!("cannot lex {:?} (line {})", c, line),
        ));
    }
    toks.push(Tok { kind: TokKind::Eof, val: TokVal::None, line });
    Ok(toks)
}
