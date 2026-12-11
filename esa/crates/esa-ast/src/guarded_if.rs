//! Shared syntax restriction for exact integer tests in ordinary if.
use crate::Node;

pub fn integer_if_test(node: &Node) -> Option<(&str, &Node, &Node)> {
    let Node::BinOp { op, l, r } = node else { return None; };
    (matches!(op.as_str(), "==" | "/=" | "=:=" | "=/=" | "<" | "=<" | ">" | ">=")
        && matches!(&**l, Node::Int(_) | Node::Var(_))
        && matches!(&**r, Node::Int(_) | Node::Var(_)))
        .then_some((op.as_str(), &**l, &**r))
}
