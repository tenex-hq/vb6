//! Tests for indexed properties in the designer block of a form file.
//!
//! `ActiveX` controls save list-valued properties one element per line, with
//! the element index in parentheses: `TabCaption(0) = "First"`. Each element
//! has to stay in the control's properties under its indexed name.

use std::collections::HashMap;

use either::Either;
use vb6parse::language::{Control, ControlKind, FormRoot};
use vb6parse::*;

const FORM: &str = r#"VERSION 5.00
Object = "{BDC217C8-ED16-11CD-956C-0000C04E4C0A}#1.1#0"; "TABCTL32.OCX"
Object = "{CDE57A40-8B86-11D0-B3C6-00A0C90AEA82}#1.0#0"; "MSDATGRD.OCX"
Begin VB.Form frmOptions
   Caption         =   "Options"
   ClientHeight    =   3000
   ClientWidth     =   4000
   Begin TabDlg.SSTab tabPages
      Height          =   2400
      Left            =   120
      TabIndex        =   0
      Top             =   120
      Width           =   3720
      Tabs            =   3
      Tab             =   1
      TabCaption(0)   =   "General"
      TabPicture(0)   =   "frmOptions.frx":0000
      Tab(0).ControlEnabled=   0   'False
      Tab(0).Control(0)=   "txtName"
      Tab(0).ControlCount=   1
      TabCaption(1)   =   "View"
      TabPicture(1)   =   "frmOptions.frx":0022
      TabCaption(2)   =   "Advanced"
      Cell( 1 , 2 )   =   7
      Caption         =   "After the indexed lines"
   End
   Begin MSDataGridLib.DataGrid grdItems
      Height          =   1000
      Left            =   120
      TabIndex        =   1
      Top             =   1800
      Width           =   3000
      Object.Height          =   14
      BeginProperty Column00
         DataField       =   "Code"
         Caption         =   "Code"
         Width(0)        =   900
         Width(1)        =   1200
      EndProperty
   End
End
Attribute VB_Name = "frmOptions"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
"#;

fn parse_form() -> FormFile {
    let source = SourceFile::decode_with_replacement("frmOptions.frm", FORM.as_bytes())
        .expect("decode the test form");
    let (form_file, failures) = FormFile::parse(&source).unpack();
    assert!(failures.is_empty(), "unexpected failures: {failures:?}");
    form_file.expect("parse the test form")
}

fn controls(form_file: &FormFile) -> &[Control] {
    let FormRoot::Form(form) = &form_file.form else {
        panic!("expected a VB.Form root");
    };
    &form.controls
}

fn custom_properties(control: &Control) -> &HashMap<String, String> {
    let ControlKind::Custom { properties, .. } = control.kind() else {
        panic!("expected {} to be a custom control", control.name());
    };
    &properties.property_store
}

#[test]
fn indexed_properties_are_kept() {
    let form_file = parse_form();
    let controls = controls(&form_file);
    let tab = controls
        .iter()
        .find(|c| c.name() == "tabPages")
        .expect("tab control");
    let props = custom_properties(tab);

    assert_eq!(props.get("TabCaption(0)").map(String::as_str), Some("General"));
    assert_eq!(props.get("TabCaption(1)").map(String::as_str), Some("View"));
    assert_eq!(props.get("TabCaption(2)").map(String::as_str), Some("Advanced"));
    assert_eq!(
        props.get("TabPicture(0)").map(String::as_str),
        Some("\"frmOptions.frx\":0000")
    );
    assert_eq!(
        props.get("TabPicture(1)").map(String::as_str),
        Some("\"frmOptions.frx\":0022")
    );
}

#[test]
fn whitespace_inside_the_index_is_dropped() {
    let form_file = parse_form();
    let tab = controls(&form_file)
        .iter()
        .find(|c| c.name() == "tabPages")
        .expect("tab control");
    assert_eq!(
        custom_properties(tab).get("Cell(1,2)").map(String::as_str),
        Some("7")
    );
}

#[test]
fn properties_around_indexed_lines_are_kept() {
    let form_file = parse_form();
    let tab = controls(&form_file)
        .iter()
        .find(|c| c.name() == "tabPages")
        .expect("tab control");
    let props = custom_properties(tab);

    for key in ["Height", "Left", "TabIndex", "Top", "Width", "Tabs", "Tab"] {
        assert!(props.contains_key(key), "missing {key}");
    }
    assert_eq!(
        props.get("Caption").map(String::as_str),
        Some("After the indexed lines")
    );
    // 8 plain properties, 5 indexed ones, 3 members of an indexed item and
    // the two-dimensional Cell(1,2). Nothing else, in particular no
    // `ControlCount` split off from `Tab(0).ControlCount`.
    assert_eq!(props.len(), 17, "properties: {props:?}");
}

#[test]
fn members_of_indexed_items_are_kept() {
    let form_file = parse_form();
    let tab = controls(&form_file)
        .iter()
        .find(|c| c.name() == "tabPages")
        .expect("tab control");
    let props = custom_properties(tab);

    assert_eq!(
        props.get("Tab(0).ControlEnabled").map(String::as_str),
        Some("0")
    );
    assert_eq!(props.get("Tab(0).ControlCount").map(String::as_str), Some("1"));
    assert_eq!(
        props.get("Tab(0).Control(0)").map(String::as_str),
        Some("txtName")
    );
    assert!(!props.contains_key("ControlCount"));
    assert!(!props.contains_key("ControlEnabled"));
}

#[test]
fn indexed_properties_inside_a_property_group_are_kept() {
    let form_file = parse_form();
    let grid = controls(&form_file)
        .iter()
        .find(|c| c.name() == "grdItems")
        .expect("grid control");
    let ControlKind::Custom {
        property_groups, ..
    } = grid.kind()
    else {
        panic!("expected the grid to be a custom control");
    };
    let column = property_groups
        .iter()
        .find(|g| g.name == "Column00")
        .expect("Column00 group");

    let value = |key: &str| match column.properties.get(key) {
        Some(Either::Left(value)) => Some(value.as_str()),
        _ => None,
    };
    assert_eq!(value("Width(0)"), Some("900"));
    assert_eq!(value("Width(1)"), Some("1200"));
    assert_eq!(value("DataField"), Some("\"Code\""));
}

#[test]
fn indexed_property_on_the_form_root_does_not_hide_later_controls() {
    let source = r#"VERSION 5.00
Begin VB.Form frmPlain
   Caption         =   "Plain"
   Custom(0)       =   1
   Begin VB.Label lblOne
      Caption         =   "One"
   End
End
Attribute VB_Name = "frmPlain"
"#;
    let source = SourceFile::decode_with_replacement("frmPlain.frm", source.as_bytes())
        .expect("decode");
    let (form_file, _) = FormFile::parse(&source).unpack();
    let form_file = form_file.expect("parse");
    let FormRoot::Form(form) = &form_file.form else {
        panic!("expected a VB.Form root");
    };
    assert_eq!(form.properties.caption, "Plain");
    assert_eq!(form.controls.len(), 1);
    assert_eq!(form.controls[0].name(), "lblOne");
}

#[test]
fn object_member_does_not_overwrite_the_designer_value() {
    let form_file = parse_form();
    let grid = controls(&form_file)
        .iter()
        .find(|c| c.name() == "grdItems")
        .expect("grid control");
    let props = custom_properties(grid);
    assert_eq!(props.get("Height").map(String::as_str), Some("1000"));
    assert_eq!(props.get("Object.Height").map(String::as_str), Some("14"));
}
