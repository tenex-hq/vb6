//! Tests for identifiers that contain letters outside ASCII.
//!
//! VB6 accepts the letters of the ANSI code page in identifiers. Source files
//! are stored in that code page, and `vb6parse` decodes them as Windows-1252,
//! so a German module arrives with names such as `Größe` and `DateiLöschen`.

use vb6parse::io::encode_windows_1252;
use vb6parse::*;

/// A module stored as Windows-1252 bytes, with umlauts and `ß` in variable,
/// procedure and parameter names.
const MODULE_BYTES: &[u8] = b"Attribute VB_Name = \"modMa\xDFe\"\r\n\
Option Explicit\r\n\
\r\n\
Private Gr\xF6\xDFe As Double\r\n\
\r\n\
Public Sub DateiL\xF6schen(ByVal \xC4nderung As Long)\r\n\
    ' Kommentar mit \xE4\xF6\xFC\r\n\
    Gr\xF6\xDFe = \xC4nderung * 2\r\n\
    If Gr\xF6\xDFe > 0 Then Gr\xF6\xDFe = 0\r\n\
End Sub\r\n";

#[test]
fn module_with_letters_outside_ascii_parses_without_errors() {
    let source = SourceFile::decode_with_replacement("modMasse.bas", MODULE_BYTES)
        .expect("Windows-1252 decodes every byte");

    let (cst_opt, failures) = ConcreteSyntaxTree::from_source(&source).unpack();

    assert!(failures.is_empty(), "unexpected failures: {failures:?}");
    let cst = cst_opt.expect("CST should parse successfully");

    let tree = format!("{:?}", cst.to_serializable());
    assert!(!tree.contains("Unknown"), "no Unknown tokens expected");
}

/// The CST gives back the decoded text unchanged, and encoding it again gives
/// back the original bytes.
#[test]
fn module_with_letters_outside_ascii_round_trips() {
    let source = SourceFile::decode_with_replacement("modMasse.bas", MODULE_BYTES)
        .expect("Windows-1252 decodes every byte");

    let (cst_opt, _failures) = ConcreteSyntaxTree::from_source(&source).unpack();
    let cst = cst_opt.expect("CST should parse successfully");

    assert_eq!(cst.text(), source.source_stream().contents);
    assert_eq!(
        encode_windows_1252(&cst.text()).expect("only Windows-1252 characters"),
        MODULE_BYTES
    );
}

#[test]
fn module_file_with_letters_outside_ascii_has_no_failures() {
    let source = SourceFile::decode_with_replacement("modMasse.bas", MODULE_BYTES)
        .expect("Windows-1252 decodes every byte");

    let (module_opt, failures) = ModuleFile::parse(&source).unpack();

    assert!(failures.is_empty(), "unexpected failures: {failures:?}");
    assert!(module_opt.is_some());
}
