//! Tests for a With block written on one line (`With o: .a = 1: End With`).
//!
//! VB6 accepts the whole block on one line. Before this fix the parser skipped
//! to the end of the line after the With expression, so the body and the
//! `End With` were taken as tokens and the block swallowed the statements
//! that followed it.

use vb6parse::*;

#[test]
fn one_line_with_keeps_its_body_and_end() {
    let code = "Function F() As T\n    With F: .r = v: .phi = 1: End With\n    x = 2\nEnd Function\n";
    let (cst_opt, failures) = ConcreteSyntaxTree::from_text("test.bas", code).unpack();
    assert_eq!(failures.len(), 0);
    let cst = cst_opt.expect("CST should parse");
    let with = cst.find(SyntaxKind::WithStatement).expect("With statement");
    let body = with.children().iter().find(|c| c.kind() == SyntaxKind::StatementList).cloned().expect("body");
    let assigns = body.children().iter().filter(|c| c.kind() == SyntaxKind::AssignmentStatement).count();
    assert_eq!(assigns, 2, "{}", with.text());
    assert!(with.text().trim_end().ends_with("End With"), "{}", with.text());
    assert!(!with.text().contains("x = 2"), "the next statement stays outside: {}", with.text());
}

#[test]
fn multi_line_with_is_unchanged() {
    let code = "Sub S()\n    With o\n        .a = 1\n    End With\nEnd Sub\n";
    let (cst_opt, failures) = ConcreteSyntaxTree::from_text("test.bas", code).unpack();
    assert_eq!(failures.len(), 0);
    let cst = cst_opt.expect("CST should parse");
    let with = cst.find(SyntaxKind::WithStatement).expect("With statement");
    assert!(with.text().contains(".a = 1"));
}
