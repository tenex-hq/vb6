//! Tests for controls placed inside `ActiveX` (OCX) containers.
//!
//! Containers are not limited to the intrinsic `VB.Frame` and `VB.PictureBox`.
//! A tab control (`TabDlg.SSTab`), a toolbar (`MSComctlLib.Toolbar`) or any
//! third-party control can hold child controls, and the form file nests them
//! in `Begin ... End` blocks just like a frame does.

use vb6parse::language::{Control, ControlKind, FormRoot};
use vb6parse::*;

const FORM: &str = r#"VERSION 5.00
Object = "{BDC217C8-ED16-11CD-956C-0000C04E4C0A}#1.1#0"; "TABCTL32.OCX"
Object = "{831FDD16-0C5C-11D2-A9FC-0000F8754DA1}#2.0#0"; "MSCOMCTL.OCX"
Begin VB.Form frmSettings
   Caption         =   "Settings"
   ClientHeight    =   3000
   ClientWidth     =   4000
   Begin MSComctlLib.Toolbar tbMain
      Align           =   1  'Align Top
      Height          =   420
      Left            =   0
      TabIndex        =   0
      Top             =   0
      Width           =   4000
      Begin VB.ComboBox cboZoom
         Height          =   315
         Left            =   1200
         TabIndex        =   1
         Top             =   30
         Width           =   900
      End
   End
   Begin TabDlg.SSTab tabPages
      Height          =   2400
      Left            =   120
      TabIndex        =   2
      Top             =   480
      Width           =   3720
      Tabs            =   2
      TabCaption(0)   =   "First"
      TabCaption(1)   =   "Second"
      Begin VB.TextBox txtWidth
         Height          =   285
         Left            =   240
         TabIndex        =   3
         Top             =   480
         Width           =   1215
      End
      Begin VB.Frame fraUnits
         Caption         =   "Units"
         Height          =   1000
         Left            =   -74760
         TabIndex        =   4
         Top             =   480
         Width           =   2000
         Begin VB.OptionButton optMetric
            Caption         =   "Metric"
            Height          =   255
            Left            =   120
            TabIndex        =   5
            Top             =   240
            Width           =   1000
         End
      End
   End
   Begin VB.Label lblStatus
      Caption         =   "Ready"
      Height          =   255
      Left            =   120
      TabIndex        =   6
      Top             =   2700
      Width           =   2000
   End
End
Attribute VB_Name = "frmSettings"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
"#;

fn parse_form() -> Vec<Control> {
    let source =
        SourceFile::decode_with_replacement("frmSettings.frm", FORM.as_bytes()).expect("decodes");
    let (form_file_opt, failures) = FormFile::parse(&source).unpack();

    assert!(failures.is_empty(), "unexpected failures: {failures:?}");
    let form_file = form_file_opt.expect("form should parse");

    let FormRoot::Form(form) = form_file.form else {
        panic!("expected a VB.Form");
    };
    form.controls
}

fn names<'a>(controls: impl Iterator<Item = &'a Control>) -> Vec<&'a str> {
    controls.map(Control::name).collect()
}

#[test]
fn toolbar_keeps_its_child_control() {
    let controls = parse_form();
    let toolbar = &controls[0];

    assert_eq!(toolbar.name(), "tbMain");
    assert!(matches!(toolbar.kind(), ControlKind::Custom { .. }));
    assert!(toolbar.kind().has_children());
    assert_eq!(
        names(toolbar.kind().children().expect("a container")),
        vec!["cboZoom"]
    );
}

#[test]
fn tab_control_keeps_children_and_grandchildren() {
    let controls = parse_form();
    let tabs = &controls[1];

    assert_eq!(tabs.name(), "tabPages");
    let ControlKind::Custom {
        properties,
        controls: children,
        ..
    } = tabs.kind()
    else {
        panic!("expected a custom control");
    };

    // The OCX's own properties are still there.
    assert_eq!(
        properties.property_store.get("Tabs").map(String::as_str),
        Some("2")
    );
    assert_eq!(names(children.iter()), vec!["txtWidth", "fraUnits"]);
    assert_eq!(
        names(children[1].kind().children().expect("a frame")),
        vec!["optMetric"]
    );
}

#[test]
fn every_control_in_the_form_is_reachable() {
    fn walk<'a>(control: &'a Control, found: &mut Vec<&'a str>) {
        found.push(control.name());
        for child in control.kind().children().into_iter().flatten() {
            walk(child, found);
        }
    }

    let controls = parse_form();
    let mut found = Vec::new();
    for control in &controls {
        walk(control, &mut found);
    }

    assert_eq!(
        found,
        vec![
            "tbMain",
            "cboZoom",
            "tabPages",
            "txtWidth",
            "fraUnits",
            "optMetric",
            "lblStatus"
        ]
    );
}
