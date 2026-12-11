//! Shared syntax restriction for exact integer tests in ordinary if.
use crate::Node;

pub fn integer_if_test(node: &Node) -> Option<(&str, &Node, &Node)> {
    let Node::BinOp { op, l, r } = node else { return None; };
    (matches!(op.as_str(), "==" | "/=" | "=:=" | "=/=" | "<" | "=<" | ">" | ">=")
        && matches!(&**l, Node::Int(_) | Node::Var(_))
        && matches!(&**r, Node::Int(_) | Node::Var(_)))
        .then_some((op.as_str(), &**l, &**r))
}


/// Source subset for a discarded if arm: ordinary, newline-terminated
/// output only. Value-bearing if forms never use this admission.
/// Return its syntactic I64 candidates; the emitter must prove their
/// actual typed settled values, including in statically untaken arms.
pub fn integer_if_print_args(node: &Node) -> Option<&[Node]> {
    let Node::Call { module: Some(module), name, args } = node else { return None; };
    if module != "io" || name != "format" {
        return None;
    }
    let (format, items) = match args.as_slice() {
        [Node::Str(format)] => (format, &[][..]),
        [Node::Str(format), Node::List { items, tail: None }] => (format, items.as_slice()),
        _ => return None,
    };
    if format.len() > 256 || items.len() > 8
        || !items.iter().all(|item| matches!(item, Node::Int(_) | Node::Var(_)))
        || !format.bytes().all(|c| (b' '..=b'~').contains(&c))
    {
        return None;
    }
    let mut bytes = format.bytes();
    let mut arity = 0;
    let mut line_ended = false;
    while let Some(byte) = bytes.next() {
        line_ended = false;
        if byte == b'~' {
            match bytes.next()? {
                b'~' => {}
                b'n' => line_ended = true,
                b'p' | b'w' => arity += 1,
                _ => return None,
            }
        }
    }
    (line_ended && arity == items.len()).then_some(items)
}

pub fn integer_if_print_body(body: &[Node]) -> bool {
    !body.is_empty() && body.len() <= 8
        && body.iter().all(|stmt| integer_if_print_args(stmt).is_some())
}


#[cfg(test)]
mod tests {
    use super::*;

    fn print(format: &str, items: Vec<Node>) -> Node {
        Node::Call {
            module: Some("io".into()),
            name: "format".into(),
            args: vec![Node::Str(format.into()), Node::List { items, tail: None }],
        }
    }

    #[test]
    fn guarded_if_prints_require_exact_known_arity_and_a_real_trailing_newline() {
        let x = Node::Var("X".into());
        assert!(integer_if_print_args(&print("x=~w~~done~n", vec![x.clone()])).is_some());
        assert!(integer_if_print_args(&print("literal~nnext~n", vec![])).is_some());
        for (format, args) in [
            ("escaped~~n", vec![]),
            ("~nremaining", vec![]),
            ("~p~n", vec![]),
            ("~p~n", vec![x.clone(), x.clone()]),
            ("~p~n", vec![Node::Float(3.0)]),
            ("~p~n", vec![Node::Atom("ok".into())]),
            ("~s~n", vec![x.clone()]),
            ("~B~n", vec![x]),
        ] {
            assert!(integer_if_print_args(&print(format, args)).is_none(), "{format}");
        }
    }

    #[test]
    fn guarded_if_print_bodies_have_no_assignments_and_have_a_fixed_budget() {
        let p = print("hello~n", vec![]);
        assert!(integer_if_print_body(&vec![p.clone(); 8]));
        assert!(!integer_if_print_body(&vec![p.clone(); 9]));
        assert!(!integer_if_print_body(&[Node::Int(0), p]));
        assert!(!integer_if_print_body(&[]));
    }
}
