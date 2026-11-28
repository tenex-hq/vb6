//! Tests for designer files whose root is not a form.
//!
//! A user control file (`.ctl`) has a `VB.UserControl` root and a property
//! page file (`.pag`) has a `VB.PropertyPage` root. Both use the same layout
//! as a form file: a designer block with properties and child controls,
//! attributes, then code.

use either::Either;
use vb6parse::language::{Control, ControlKind, FormRoot};
use vb6parse::parsers::SyntaxKind;
use vb6parse::*;

const USER_CONTROL: &str = r#"VERSION 5.00
Object = "{831FDD16-0C5C-11D2-A9FC-0000F8754DA1}#2.0#0"; "MSCOMCTL.OCX"
Begin VB.UserControl ucGauge
   BackColor       =   &H00FFFFFF&
   ClientHeight    =   1500
   ClientLeft      =   0
   ClientTop       =   0
   ClientWidth     =   3000
   ScaleHeight     =   1500
   ScaleWidth      =   3000
   ToolboxBitmap   =   "ucGauge.ctx":0000
   BeginProperty Font
      Name            =   "Tahoma"
      Size            =   8.25
   EndProperty
   Begin VB.Timer tmrRefresh
      Interval        =   250
      Left            =   2400
      Top             =   960
   End
   Begin VB.PictureBox picFace
      Height          =   1200
      Left            =   60
      ScaleHeight     =   1140
      ScaleWidth      =   1140
      TabIndex        =   0
      Top             =   60
      Width           =   1200
      Begin VB.Label lblValue
         Caption         =   "0"
         Height          =   255
         Left            =   120
         TabIndex        =   1
         Top             =   420
         Width           =   900
      End
   End
   Begin MSComctlLib.ProgressBar prgLevel
      Height          =   255
      Left            =   1320
      TabIndex        =   2
      Top             =   60
      Width           =   1500
   End
End
Attribute VB_Name = "ucGauge"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = True
Attribute VB_PredeclaredId = False
Attribute VB_Exposed = True
Option Explicit

Private mValue As Long

Public Property Get Value() As Long
    Value = mValue
End Property

Public Property Let Value(ByVal NewValue As Long)
    mValue = NewValue
    lblValue.Caption = CStr(NewValue)
    PropertyChanged "Value"
End Property

Private Sub tmrRefresh_Timer()
    prgLevel.Value = mValue
End Sub
"#;

const PROPERTY_PAGE: &str = r#"VERSION 5.00
Begin VB.PropertyPage ppGeneral
   Caption         =   "General"
   ClientHeight    =   2000
   ClientLeft      =   0
   ClientTop       =   0
   ClientWidth     =   4000
   PaletteMode     =   0  'Halftone
   ScaleHeight     =   2000
   ScaleWidth      =   4000
   Begin VB.TextBox txtValue
      Height          =   285
      Left            =   1200
      TabIndex        =   1
      Top             =   240
      Width           =   1215
   End
   Begin VB.Label lblValue
      Caption         =   "Value:"
      Height          =   255
      Left            =   120
      TabIndex        =   0
      Top             =   240
      Width           =   975
   End
End
Attribute VB_Name = "ppGeneral"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = True
Attribute VB_PredeclaredId = False
Attribute VB_Exposed = True
Option Explicit

Private Sub txtValue_Change()
    Changed = True
End Sub

Private Sub PropertyPage_ApplyChanges()
    SelectedControls(0).Value = Val(txtValue.Text)
End Sub
"#;

fn parse(file_name: &str, text: &str) -> FormFile {
    let source =
        SourceFile::decode_with_replacement(file_name, text.as_bytes()).expect("decode fixture");
    let (form_file, failures) = FormFile::parse(&source).unpack();
    assert!(failures.is_empty(), "unexpected failures: {failures:?}");
    form_file.expect("parse fixture")
}

fn procedure_count(form_file: &FormFile) -> usize {
    form_file
        .cst
        .to_root_node()
        .children()
        .iter()
        .filter(|node| {
            matches!(
                node.kind(),
                SyntaxKind::SubStatement
                    | SyntaxKind::FunctionStatement
                    | SyntaxKind::PropertyStatement
            )
        })
        .count()
}

#[test]
fn user_control_root_is_kept() {
    let form_file = parse("ucGauge.ctl", USER_CONTROL);

    assert!(form_file.form.is_user_control());
    assert!(!form_file.form.is_form());
    assert_eq!(form_file.form.name(), "ucGauge");
    assert_eq!(form_file.attributes.name, "ucGauge");
    assert_eq!(form_file.objects.len(), 1);

    let FormRoot::UserControl(user_control) = &form_file.form else {
        panic!("expected a UserControl root, got {}", form_file.form);
    };
    let props = &user_control.properties.property_store;
    assert_eq!(props.get("ClientWidth").map(String::as_str), Some("3000"));
    assert_eq!(props.get("ScaleHeight").map(String::as_str), Some("1500"));
    assert_eq!(
        props.get("ToolboxBitmap").map(String::as_str),
        Some("\"ucGauge.ctx\":0000")
    );
    assert_eq!(props.len(), 8, "properties: {props:?}");

    assert_eq!(user_control.property_groups.len(), 1);
    let font = &user_control.property_groups[0];
    assert_eq!(font.name, "Font");
    assert_eq!(
        font.properties.get("Name"),
        Some(&Either::Left("\"Tahoma\"".to_string()))
    );
}

#[test]
fn user_control_children_are_kept() {
    let form_file = parse("ucGauge.ctl", USER_CONTROL);
    let controls = form_file.form.controls();

    let names: Vec<&str> = controls.iter().map(Control::name).collect();
    assert_eq!(names, ["tmrRefresh", "picFace", "prgLevel"]);
    assert!(matches!(controls[0].kind(), ControlKind::Timer { .. }));
    assert!(matches!(controls[2].kind(), ControlKind::Custom { .. }));

    let ControlKind::PictureBox {
        controls: inner, ..
    } = controls[1].kind()
    else {
        panic!("expected a PictureBox");
    };
    assert_eq!(inner.len(), 1);
    assert_eq!(inner[0].name(), "lblValue");
    assert_eq!(form_file.form.menus().len(), 0);
}

#[test]
fn user_control_code_is_parsed() {
    let form_file = parse("ucGauge.ctl", USER_CONTROL);
    // Property Get, Property Let and the timer event handler.
    assert_eq!(procedure_count(&form_file), 3);
}

#[test]
fn property_page_root_is_kept() {
    let form_file = parse("ppGeneral.pag", PROPERTY_PAGE);

    assert!(form_file.form.is_property_page());
    assert_eq!(form_file.form.name(), "ppGeneral");
    assert_eq!(form_file.attributes.name, "ppGeneral");

    let FormRoot::PropertyPage(page) = &form_file.form else {
        panic!("expected a PropertyPage root, got {}", form_file.form);
    };
    let props = &page.properties.property_store;
    assert_eq!(props.get("Caption").map(String::as_str), Some("General"));
    assert_eq!(props.get("PaletteMode").map(String::as_str), Some("0"));
    assert_eq!(props.len(), 8, "properties: {props:?}");
    assert_eq!(page.property_groups.len(), 0);

    let names: Vec<&str> = form_file.form.controls().iter().map(Control::name).collect();
    assert_eq!(names, ["txtValue", "lblValue"]);
    assert!(matches!(
        form_file.form.controls()[0].kind(),
        ControlKind::TextBox { .. }
    ));
    assert_eq!(procedure_count(&form_file), 2);
}

#[test]
fn display_names_the_root_kind() {
    let user_control = parse("ucGauge.ctl", USER_CONTROL);
    assert_eq!(user_control.form.to_string(), "UserControl: ucGauge");
    let page = parse("ppGeneral.pag", PROPERTY_PAGE);
    assert_eq!(page.form.to_string(), "PropertyPage: ppGeneral");
}

#[test]
fn form_roots_are_unchanged() {
    let form = parse(
        "frmPlain.frm",
        "VERSION 5.00\nBegin VB.Form frmPlain\n   Caption = \"Plain\"\nEnd\nAttribute VB_Name = \"frmPlain\"\n",
    );
    assert!(form.form.is_form());
    let mdi = parse(
        "mdiMain.frm",
        "VERSION 5.00\nBegin VB.MDIForm mdiMain\n   Caption = \"Main\"\nEnd\nAttribute VB_Name = \"mdiMain\"\n",
    );
    assert!(mdi.form.is_mdi_form());
}
