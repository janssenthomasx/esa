//! Finite syntax proof shared by integer-cons emission and subtraction.
use crate::Node;

pub const MAX_CLOSED_INTEGER_LIST_ITEMS: usize = 16;
pub const MAX_CLOSED_INTEGER_LIST_NODES: usize = 64;

/// Read only literal heads and literal list tails, in order. Every
/// syntactic list node (including an explicit empty tail)
/// costs one node of the caller's proof budget. No evaluator is used.
pub fn closed_integer_literal_list(node: &Node, remaining: &mut usize) -> Option<Vec<i64>> {
    let mut node = node;
    let mut integers = Vec::new();
    loop {
        *remaining = (*remaining).checked_sub(1)?;
        let Node::List { items, tail } = node else { return None; };
        if items.len() > MAX_CLOSED_INTEGER_LIST_ITEMS - integers.len() {
            return None;
        }
        for item in items {
            let Node::Int(value) = item else { return None; };
            integers.push(*value);
        }
        match tail.as_deref() {
            Some(next) => node = next,
            None => return Some(integers),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(heads: &[i64], tail: Option<Node>) -> Node {
        Node::List { items: heads.iter().map(|n| Node::Int(*n)).collect(), tail: tail.map(Box::new) }
    }

    #[test]
    fn reads_literal_cons_in_order_and_charges_each_tail() {
        let node = list(&[3, 1], Some(list(&[2, -1], Some(list(&[], None)))));
        let mut budget = 3;
        assert_eq!(closed_integer_literal_list(&node, &mut budget), Some(vec![3, 1, 2, -1]));
        assert_eq!(budget, 0);
        assert_eq!(closed_integer_literal_list(&node, &mut 2), None);
    }

    #[test]
    fn rejects_overwide_or_unproved_literal_tails_without_interpreting_them() {
        let edge = list(&[0; 8], Some(list(&[1; 8], None)));
        let wide = list(&[0; 8], Some(list(&[1; 9], None)));
        assert_eq!(closed_integer_literal_list(&edge, &mut 2).unwrap().len(), 16);
        assert_eq!(closed_integer_literal_list(&wide, &mut 2), None);
        for tail in [
            Node::Var("Tail".into()),
            Node::Atom("nonlist".into()),
            Node::List { items: vec![Node::Float(2.0)], tail: None },
            Node::Call { module: None, name: "compute".into(), args: vec![] },
            Node::BinOp { op: "++".into(), l: Box::new(list(&[1], None)), r: Box::new(list(&[2], None)) },
        ] {
            assert_eq!(closed_integer_literal_list(&list(&[1], Some(tail)), &mut 4), None);
        }
    }
}
