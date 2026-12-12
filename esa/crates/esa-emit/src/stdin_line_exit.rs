//! One explicitly bounded first-line literal search. No unrestricted IO,
//! unbounded line values, general closures, or early success on a prefix.
use crate::{print::TerminalEntry, Translator, Writer};
use esa_ast::{CaseClause, Module, Node, Refusal};

pub(crate) struct StdinLineExit {
    width: usize,
    value: u64,
}

fn refused(reason: &str) -> Refusal {
    Refusal::new("4010", format!("--stdin-line-exit: {reason}"))
}

fn case_of<'a>(
    body: &'a [Node], module: &str, function: &str,
) -> Option<(&'a [Node], &'a [CaseClause])> {
    let [Node::Case { expr, clauses }] = body else { return None };
    let Node::Call { module: Some(m), name, args } = expr.as_ref() else { return None };
    if m != module || name != function
        || clauses.iter().any(|c| c.from_if || c.integer_case_guards)
    {
        return None;
    }
    Some((args, clauses))
}

fn halt(c: &CaseClause, rc: i64) -> bool {
    c.guard.is_none() && matches!(c.body.as_slice(),
        [Node::Call { module: Some(m), name, args }]
        if m == "erlang" && name == "halt" && args.as_slice() == [Node::Int(rc)])
}

fn wildcard(c: &CaseClause, rc: i64) -> bool {
    matches!(&c.pat, Node::Var(v) if v == "_") && halt(c, rc)
}

fn bounded_line(c: &CaseClause) -> Option<&str> {
    let Node::Var(line) = &c.pat else { return None };
    let [Node::BinOp { op, l, r }] = c.guard.as_deref()? else { return None };
    if line == "_" || op != "=<" || !matches!(r.as_ref(), Node::Int(64)) {
        return None;
    }
    match l.as_ref() {
        Node::Call { module: Some(m), name, args } if m == "erlang" && name == "length"
            && matches!(args.as_slice(), [Node::Var(v)] if v == line) => Some(line),
        _ => None,
    }
}

fn comparison(node: &Node, param: &str, operator: &str, limit: i64) -> bool {
    matches!(node, Node::BinOp { op, l, r } if op == operator
        && matches!(l.as_ref(), Node::Var(x) if x == param)
        && matches!(r.as_ref(), Node::Int(i) if *i == limit))
}

// Require the source itself to reject NUL and non-ASCII input.
fn checked_ascii<'a>(body: &'a [Node], line: &str) -> Option<&'a [Node]> {
    let ([Node::Fun { params, body }, Node::Var(input)], [yes, no]) =
        case_of(body, "lists", "all")? else { return None };
    let [Node::Var(p)] = params.as_slice() else { return None };
    let [Node::BinOp { op, l, r }] = body.as_slice() else { return None };
    if input != line || p == "_" || p == line || op != "andalso"
        || !comparison(l, p, ">", 0) || !comparison(r, p, "<", 128)
        || !matches!(&yes.pat, Node::Atom(atom) if atom == "true") || yes.guard.is_some()
        || !matches!(&no.pat, Node::Atom(atom) if atom == "false") || !halt(no, 2)
    {
        return None;
    }
    Some(&yes.body)
}

impl StdinLineExit {
    fn checked(module: &Module) -> Result<Self, Refusal> {
        let only_main = || refused("requires a single unguarded exported main/0");
        if module.name.is_none() || module.has_opaque_attributes || !module.records.is_empty()
            || !matches!(module.exports.as_slice(), [(name, 0)] if name == "main")
        {
            return Err(only_main());
        }
        let [((name, 0), clauses)] = module.funcs.as_slice() else { return Err(only_main()) };
        let [main] = clauses.as_slice() else { return Err(only_main()) };
        if name != "main" || main.name != "main" || !main.args.is_empty()
            || main.guard.is_some() || main.integer_guard_alternatives
        {
            return Err(only_main());
        }
        let Some(([Node::Str(prompt)], [eof, error, line, overflow])) =
            case_of(&main.body, "io", "get_line") else {
                return Err(refused("expected one io:get_line with four explicit branches"));
            };
        if !prompt.is_empty() || !matches!(&eof.pat, Node::Atom(v) if v == "eof")
            || !halt(eof, 1) || !halt(error, 2) || !wildcard(overflow, 2)
            || !matches!(&error.pat, Node::Tuple(xs)
                if matches!(xs.as_slice(), [Node::Atom(a), Node::Var(v)] if a == "error" && v == "_"))
        {
            return Err(refused("expected empty prompt, eof -> 1, error and overflow -> 2"));
        }
        let var = bounded_line(line)
            .ok_or_else(|| refused("expected erlang:length(Line) =< 64"))?;
        let search = checked_ascii(&line.body, var)
            .ok_or_else(|| refused("expected lists:all requiring 0 < byte < 128"))?;
        let Some(([Node::Var(input), Node::Str(key)], [miss, found])) =
            case_of(search, "string", "str") else {
                return Err(refused("expected one string:str(Line, Literal)"));
            };
        if input != var || !matches!(&miss.pat, Node::Int(0)) || !halt(miss, 1) || !wildcard(found, 0)
            || !(1..=8).contains(&key.len()) || !key.bytes().all(|b| (32..=126).contains(&b))
        {
            return Err(refused("expected 1 to 8 printable ASCII bytes, miss -> 1 and hit -> 0"));
        }
        Ok(Self {
            width: key.len(),
            value: key.bytes().fold(0u64, |acc, b| acc * 256 + u64::from(b)),
        })
    }

    pub(crate) fn emit_main(&self, out: &mut Writer) {
        // Exact base-256 suffix, not a hash. Width <= 8 bounds the
        // multiplication to 56 retained bits and one input byte. Only
        // compiler-produced numeric constants are written into the code.
        out.open("fn main() -> i32");
        out.w(&format!("let width: u64 = {};", self.width));
        out.w(&format!("let divisor: u64 = {};", 1u64 << (8 * (self.width - 1))));
        out.w(&format!("let key: u64 = {};", self.value));
        for line in READ_LINE.lines() {
            out.w(line);
        }
        out.close_nosemi();
    }
}

impl Translator {
    pub fn emit_stdin_line_exit(module: Module, src_name: String) -> Result<String, Refusal> {
        if !src_name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) {
            return Err(refused("requires a simple source file name"));
        }
        let plan = StdinLineExit::checked(&module)?;
        let mut translator = Self::new(module, src_name)?;
        translator.infer()?;
        translator.lower_program(Some(TerminalEntry::StdinLine(&plan)))
    }
}

// stdin is borrowed (sa_std/io/io.sai); no close, read_line handle, or
// secondary buffer. Each successful non-LF read increments count or exits,
// so there are at most 65 reads. An LF adds one character except after CR:
// OTP normalizes CRLF to LF, retains a lone CR. Neither CR nor LF occurs
// in the admitted needle. A match is provisional until the line passes
// length, ASCII and I/O checks.
const READ_LINE: &str = r#"let h = sla_io_stdin();
let byte: u8 = 0;
let n: u64 = 0;
let count: u64 = 0;
let previous: u8 = 0;
let window: u64 = 0;
let status: i32 = 1;
let done: u64 = 0;
while done == 0 {
    let rc = sla_io_read(h, &byte, 1, &n);
    if rc != 0 { return 2; };
    if n > 1 { return 2; };
    if n == 0 {
        if count == 0 { return 1; };
        done = 1;
    } else if byte == 10 {
        if previous != 13 {
            if count >= 64 { return 2; };
        };
        done = 1;
    } else {
        if count >= 64 { return 2; };
        count = count + 1;
        if byte == 0 {
            status = 2;
        } else if byte >= 128 {
            status = 2;
        } else if status == 1 {
            window = (window % divisor) * 256 + (byte as u64);
            if count >= width {
                if window == key { status = 0; };
            };
        };
        previous = byte;
    };
}
return status;"#;
