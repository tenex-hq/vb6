//! Tests for call statements on a member of an indexed element (`a(i).Run`).
//!
//! VB6 accepts `a(i).Method` and `a(i).Method x, y` as statements. Before this
//! fix the call statement ended after `a(i)`, and `.Method` became a second
//! statement that reads as a With member.

use vb6parse::*;

fn calls(code: &str) -> (Vec<String>, usize) {
    let (cst_opt, failures) = ConcreteSyntaxTree::from_text("test.bas", code).unpack();
    let cst = cst_opt.expect("CST should parse");
    let list = cst.find(SyntaxKind::StatementList).expect("statement list");
    let stmts = list
        .children()
        .iter()
        .filter(|c| c.kind() == SyntaxKind::CallStatement)
        .map(|c| c.text().trim().to_string())
        .collect();
    (stmts, failures.len())
}

#[test]
fn member_of_indexed_element_is_one_statement() {
    let (s, failures) = calls("Sub F()\n    a(n).Run\nEnd Sub\n");
    assert_eq!(failures, 0);
    assert_eq!(s, vec!["a(n).Run"]);
}

#[test]
fn arguments_go_with_the_last_member() {
    let (s, failures) = calls("Sub F()\n    a(n).Run 1, 2\n    o.b(1).c(2).d x\n    a(1).b(2)\nEnd Sub\n");
    assert_eq!(failures, 0);
    assert_eq!(s, vec!["a(n).Run 1, 2", "o.b(1).c(2).d x", "a(1).b(2)"]);
}

#[test]
fn colon_and_comment_end_the_statement() {
    let (s, failures) = calls("Sub F()\n    a(n).Run: b(1).Go ' done\nEnd Sub\n");
    assert_eq!(failures, 0);
    assert_eq!(s, vec!["a(n).Run", "b(1).Go"]);
}

#[test]
fn plain_calls_are_unchanged() {
    let (s, failures) = calls("Sub F()\n    Foo(1)\n    Bar 1, 2\n    obj.Method (x)\nEnd Sub\n");
    assert_eq!(failures, 0);
    assert_eq!(s, vec!["Foo(1)", "Bar 1, 2", "obj.Method (x)"]);
}
