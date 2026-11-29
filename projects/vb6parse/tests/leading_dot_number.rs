//! Tests for numeric literals written with a leading dot (`.5`).
//!
//! VB6 accepts `.5` as a number. Before this fix the lexer produced a period
//! operator followed by the integer `5`, so `x = y + .5` parsed as a member
//! access and failed.

use vb6parse::*;

fn parse(code: &str) -> (String, usize) {
    let (cst_opt, failures) = ConcreteSyntaxTree::from_text("test.bas", code).unpack();
    let cst = cst_opt.expect("CST should parse");
    (format!("{:?}", cst.to_serializable()), failures.len())
}

#[test]
fn leading_dot_number_after_operator() {
    let (tree, failures) = parse("Sub F()\n    x = y + .5\nEnd Sub\n");
    assert_eq!(failures, 0, "{tree}");
    assert!(tree.contains("\".5\""), "literal .5 expected: {tree}");
    assert!(!tree.contains("PeriodOperator"), "no period operator expected: {tree}");
}

#[test]
fn leading_dot_number_with_exponent_and_suffix() {
    let (tree, failures) = parse("Sub F()\n    a = .25E-3\n    b = .5#\n    c = -.75!\nEnd Sub\n");
    assert_eq!(failures, 0, "{tree}");
    assert!(tree.contains("\".25E-3\""), "{tree}");
    assert!(tree.contains("\".5#\""), "{tree}");
    assert!(tree.contains("\".75!\""), "{tree}");
}

#[test]
fn with_member_access_is_unchanged() {
    let (tree, failures) = parse("Sub F()\n    With o\n        .Value = .5\n        .Name = .Name & \"x\"\n    End With\nEnd Sub\n");
    assert_eq!(failures, 0, "{tree}");
    assert!(tree.contains("\".5\""), "{tree}");
    assert!(tree.contains("PeriodOperator"), "With members keep their period: {tree}");
}

#[test]
fn member_access_after_identifier_is_unchanged() {
    let (tree, failures) = parse("Sub F()\n    x = a.b + 1.5\nEnd Sub\n");
    assert_eq!(failures, 0, "{tree}");
    assert!(tree.contains("\"1.5\""), "{tree}");
    assert!(tree.contains("PeriodOperator"), "{tree}");
}
