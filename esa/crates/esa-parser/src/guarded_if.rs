//! A small syntax proof for arithmetic in the ordinary integer if.
use esa_ast::guarded_if::integer_if_test;
use esa_ast::Node;

const MAX_IF_ARITHMETIC_NODES: usize = 64;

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
}
