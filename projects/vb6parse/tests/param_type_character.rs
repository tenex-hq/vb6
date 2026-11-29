//! Tests for parameters whose name carries a type character (`Sub F(a%, b$)`).
//!
//! VB6 accepts a type character on a parameter name. Before this fix the
//! parameter list ended at the type character, so the rest of the list and
//! the closing parenthesis fell outside the `ParameterList` node.

use vb6parse::*;

fn param_tokens(code: &str) -> (Vec<String>, usize) {
    let (cst_opt, failures) = ConcreteSyntaxTree::from_text("test.bas", code).unpack();
    let cst = cst_opt.expect("CST should parse");
    let list = cst.find(SyntaxKind::ParameterList).expect("ParameterList expected");
    let toks = list
        .children()
        .iter()
        .filter(|c| c.kind() != SyntaxKind::Whitespace)
        .map(|c| c.text().to_string())
        .collect();
    (toks, failures.len())
}

#[test]
fn every_type_character_stays_in_the_list() {
    let (toks, failures) = param_tokens("Function F(a%, b&, c!, d#, e@, f$) As Long\nEnd Function\n");
    assert_eq!(failures, 0);
    assert_eq!(
        toks,
        vec!["(", "a", "%", ",", "b", "&", ",", "c", "!", ",", "d", "#", ",", "e", "@", ",", "f", "$", ")"]
    );
}

#[test]
fn type_character_with_modifiers_array_and_default() {
    let (toks, failures) = param_tokens("Sub S(ByVal n%, x#(), Optional ByRef s$ = \"a\")\nEnd Sub\n");
    assert_eq!(failures, 0);
    assert_eq!(toks.first().map(String::as_str), Some("("));
    assert_eq!(toks.last().map(String::as_str), Some(")"));
    assert!(toks.contains(&"%".to_string()) && toks.contains(&"#".to_string()) && toks.contains(&"$".to_string()), "{toks:?}");
}

#[test]
fn return_type_after_suffixed_parameter_parses() {
    let (cst_opt, failures) = ConcreteSyntaxTree::from_text("test.bas", "Function G(n%) As Integer\n    G = n\nEnd Function\n").unpack();
    assert_eq!(failures.len(), 0);
    let cst = cst_opt.expect("CST should parse");
    let f = cst.find(SyntaxKind::FunctionStatement).expect("function");
    let kinds: Vec<SyntaxKind> = f.children().iter().map(vb6parse::parsers::CstNode::kind).collect();
    let pl = kinds.iter().position(|k| *k == SyntaxKind::ParameterList).expect("list");
    assert!(kinds[pl + 1..].contains(&SyntaxKind::AsKeyword), "{kinds:?}");
    assert!(!kinds[..pl].contains(&SyntaxKind::Percent) && !kinds[pl + 1..].contains(&SyntaxKind::Percent), "{kinds:?}");
}
