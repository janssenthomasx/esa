//! A small syntax proof for arithmetic in the ordinary integer if.
use esa_ast::guarded_if::integer_if_test;
use esa_ast::{Node, Refusal};

const MAX_IF_ARITHMETIC_NODES: usize = 64;
pub(crate) const MAX_IF_GUARD_ALTERNATIVES: usize = 16;
const MAX_IF_ALTERNATIVE_TESTS: usize = 64;

pub(crate) fn too_many_if_alternative_tests() -> Refusal {
    Refusal::new("4008", "if guard alternatives exceed the supported test budget".into())
}

fn join_tests(mut tests: impl Iterator<Item = Node>, op: &str) -> Node {
    let first = tests.next().expect("if guard group cannot be empty");
    tests.fold(first, |l, r| Node::BinOp {
        op: op.to_string(), l: Box::new(l), r: Box::new(r),
    })
}

pub(crate) fn normalize_integer_if_guards(groups: Vec<Vec<Node>>) -> Result<Vec<Node>, Refusal> {
    if groups.len() > 1 && groups.iter().map(Vec::len).sum::<usize>() > MAX_IF_ALTERNATIVE_TESTS {
        return Err(too_many_if_alternative_tests());
    }
    let normalize = |group: Vec<Node>| {
        group.into_iter().map(normalize_integer_if_test).collect::<Option<Vec<_>>>()
            .ok_or_else(|| Refusal::new(
                "4008", "if guards require simple integer comparisons or proved integer arithmetic".into(),
            ))
    };
    let mut normalized = groups.into_iter().map(normalize).collect::<Result<Vec<_>, _>>()?;
    if normalized.len() == 1 {
        // Keep the previous form (and emitted text) for a single
        // conjunction. Only semicolon alternatives need a tree.
        return Ok(normalized.pop().unwrap());
    }
    Ok(join_alternatives(normalized))
}

fn join_alternatives(groups: Vec<Vec<Node>>) -> Vec<Node> {
    let tests = groups.into_iter().map(|group| join_tests(group.into_iter(), "andalso"));
    vec![join_tests(tests, "orelse")]
}

pub(crate) fn join_integer_alternative_guards(
    groups: Vec<Vec<Node>>, kind: &str,
) -> Result<Vec<Node>, Refusal> {
    if groups.iter().map(Vec::len).sum::<usize>() > MAX_IF_ALTERNATIVE_TESTS {
        return Err(Refusal::new("4008", format!("{kind} guard alternatives exceed the supported test budget")));
    }
    if !groups.iter().flatten().all(|node| integer_if_test(node).is_some()) {
        return Err(Refusal::new("4008", format!("{kind} guard alternatives require simple integer comparisons")));
    }
    Ok(join_alternatives(groups))
}

/// Reduce pure checked constants and no-overflow integer identities.
/// A remaining variable is only syntactic here: the existing if
/// evaluator/emitter must still prove it is a settled source integer.
fn operand(node: Node, remaining: &mut usize) -> Option<Node> {
    *remaining = (*remaining).checked_sub(1)?;
    match node {
        Node::Int(_) | Node::Var(_) => Some(node),
        Node::UnOp { op, e } if op == "+" => operand(*e, remaining),
        Node::UnOp { op, e } if op == "-" => match operand(*e, remaining)? {
            Node::Int(n) => Some(Node::Int(n.checked_neg()?)),
            _ => None,
        },
        Node::BinOp { op, l, r } if matches!(op.as_str(), "+" | "-" | "*") => {
            let l = operand(*l, remaining)?;
            let r = operand(*r, remaining)?;
            match (op.as_str(), l, r) {
                ("+", Node::Int(l), Node::Int(r)) => Some(Node::Int(l.checked_add(r)?)),
                ("-", Node::Int(l), Node::Int(r)) => Some(Node::Int(l.checked_sub(r)?)),
                ("*", Node::Int(l), Node::Int(r)) => Some(Node::Int(l.checked_mul(r)?)),
                ("+" | "-", var @ Node::Var(_), Node::Int(0))
                | ("+", Node::Int(0), var @ Node::Var(_))
                | ("*", var @ Node::Var(_), Node::Int(1))
                | ("*", Node::Int(1), var @ Node::Var(_)) => Some(var),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn normalize_integer_if_test(test: Node) -> Option<Node> {
    if integer_if_test(&test).is_some() {
        return Some(test);
    }
    let Node::BinOp { op, l, r } = test else { return None; };
    let mut remaining = MAX_IF_ARITHMETIC_NODES;
    let (l, r) = (operand(*l, &mut remaining)?, operand(*r, &mut remaining)?);
    // Do not introduce a minimum signed literal that the existing
    // target literal/unary path may not represent.
    if matches!(&l, Node::Int(i64::MIN)) || matches!(&r, Node::Int(i64::MIN)) {
        return None;
    }
    let simple = Node::BinOp { op, l: Box::new(l), r: Box::new(r) };
    integer_if_test(&simple)?;
    Some(simple)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Parser;
    use esa_lexer::lex;

    fn expression(source: &str) -> Node {
        let mut parser = Parser::new(lex(source).unwrap());
        let node = parser.parse_expr(0).unwrap();
        assert!(parser.at_eof());
        node
    }

    #[test]
    fn guarded_if_proves_closed_trees_and_leaves_only_settled_variable_slots() {
        for (source, expected) in [
            ("7 * 6 - 2 >= 40", "40 >= 40"),
            ("-(10 - 7) * 2 =:= -6", "-6 =:= -6"),
            ("((1 - 1) + N) * (3 - 2) > M - 0", "N > M"),
            ("+N =:= 1 * M", "N =:= M"),
        ] {
            assert_eq!(normalize_integer_if_test(expression(source)), Some(expression(expected)), "{source}");
        }
    }

    #[test]
    fn guarded_if_refuses_unsupported_intermediates_and_unproved_range() {
        for source in [
            "(9223372036854775807 + 1) - 1 =:= 9223372036854775807",
            "(-9223372036854775807 - 1) < 0",
            "N + 1 > 0",
            "-N > 0",
            "N * 0 > 0",
            "N + M > 0",
            "N div 1 > 0",
            "f() + 0 > 0",
            "1.5 + 0 > 0",
        ] {
            assert_eq!(normalize_integer_if_test(expression(source)), None, "{source}");
        }
    }

    #[test]
    fn guarded_if_shares_the_proof_budget_between_both_comparison_operands() {
        let edge = format!("N{} > 0", " + 0".repeat(31));
        assert_eq!(normalize_integer_if_test(expression(&edge)), Some(expression("N > 0")));
        let too_many = format!("N{} > 0", " + 0".repeat(32));
        assert_eq!(normalize_integer_if_test(expression(&too_many)), None);
    }

    #[test]
    fn alternatives_join_each_conjunction_before_the_next_group() {
        let guards = vec![
            vec![expression("N >= 2"), expression("M >= 2")],
            vec![expression("N < 0"), expression("M =:= 0")],
        ];
        let expected = expression("(N >= 2 andalso M >= 2) orelse (N < 0 andalso M =:= 0)");
        assert_eq!(normalize_integer_if_guards(guards).unwrap(), vec![expected]);
    }

    #[test]
    fn alternatives_bound_count_and_total_tests_without_changing_one_group() {
        let one = expression("N > 0");
        let exact = vec![vec![one.clone(); 32], vec![one.clone(); 32]];
        assert!(normalize_integer_if_guards(exact).is_ok());
        let too_many = vec![vec![one.clone(); 33], vec![one.clone(); 32]];
        assert!(normalize_integer_if_guards(too_many).is_err());
        assert_eq!(normalize_integer_if_guards(vec![vec![one.clone(); 65]]).unwrap().len(), 65);
        let many = vec!["N > 0"; MAX_IF_GUARD_ALTERNATIVES + 1].join("; ");
        let source = format!("if {many} -> 1; true -> 2 end");
        let err = Parser::new(lex(&source).unwrap()).parse_expr(0).unwrap_err();
        assert!(err.msg.contains("alternative") && err.msg.contains("budget"));
    }
}
