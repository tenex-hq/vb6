//! Top-level form root types for VB6 form files.
//!
//! This module defines the type-safe representation of designer file roots.
//! A form file (`.frm`) has a `VB.Form` or `VB.MDIForm` at the top level, a
//! user control (`.ctl`) has a `VB.UserControl` and a property page (`.pag`)
//! has a `VB.PropertyPage`.
//!
//! The [`FormRoot`] enum lists these root kinds, so a caller can tell them
//! apart and still reach the name, controls and menus of any of them.

use std::fmt::{Display, Formatter};

use serde::Serialize;

use super::custom::CustomControlProperties;
use super::form::FormProperties;
use super::mdiform::MDIFormProperties;
use super::{Control, MenuControl};
use crate::files::common::PropertyGroup;

/// Top-level root of a designer file.
///
/// A form file has a standard `VB.Form` or a `VB.MDIForm` as the top-level
/// element. A user control file (`.ctl`) has a `VB.UserControl` and a
/// property page file (`.pag`) has a `VB.PropertyPage`.
///
/// # Examples
///
/// ```
/// use vb6parse::files::FormFile;
/// use vb6parse::io::SourceFile;
/// use vb6parse::language::FormRoot;
///
/// let source = r#"VERSION 5.00
/// Begin VB.Form Form1
///    Caption = "Hello World"
/// End
/// "#;
///
/// let source_file = SourceFile::decode_with_replacement("test.frm", source.as_bytes()).expect("Failed to decode");
/// let (form_file, _) = FormFile::parse(&source_file).unpack();
/// let form_file = form_file.expect("Failed to parse form file");
///
/// match &form_file.form {
///     FormRoot::Form(form) => {
///         assert_eq!(form.name, "Form1");
///         assert_eq!(form.properties.caption, "Hello World");
///     }
///     _ => panic!("Expected a Form"),
/// }
/// ```
#[derive(Debug, PartialEq, Clone, Serialize)]
pub enum FormRoot {
    /// Standard VB6 Form
    Form(Form),
    /// Multi-Document Interface Form
    MDIForm(MDIForm),
    /// User control (`VB.UserControl`, from a `.ctl` file)
    UserControl(UserControl),
    /// Property page (`VB.PropertyPage`, from a `.pag` file)
    PropertyPage(PropertyPage),
}

impl FormRoot {
    /// Get the form name (works for both `Form` and `MDIForm`).
    ///
    /// # Returns
    ///
    /// The name of the form as a string slice.
    ///
    /// # Examples
    ///
    /// ```
    /// use vb6parse::language::{FormRoot, Form};
    /// use vb6parse::language::FormProperties;
    ///
    /// let form = Form {
    ///     name: "MainForm".to_string(),
    ///     tag: String::new(),
    ///     index: 0,
    ///     properties: FormProperties::default(),
    ///     controls: Vec::new(),
    ///     menus: Vec::new(),
    /// };
    ///
    /// let root = FormRoot::Form(form);
    /// assert_eq!(root.name(), "MainForm");
    /// ```
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            FormRoot::Form(f) => &f.name,
            FormRoot::MDIForm(m) => &m.name,
            FormRoot::UserControl(u) => &u.name,
            FormRoot::PropertyPage(p) => &p.name,
        }
    }

    /// Get a mutable reference to the form name.
    ///
    /// # Returns
    ///
    /// A mutable reference to the form name string.
    #[must_use]
    pub fn name_mut(&mut self) -> &mut String {
        match self {
            FormRoot::Form(f) => &mut f.name,
            FormRoot::MDIForm(m) => &mut m.name,
            FormRoot::UserControl(u) => &mut u.name,
            FormRoot::PropertyPage(p) => &mut p.name,
        }
    }

    /// Get a reference to child controls.
    ///
    /// # Returns
    ///
    /// A slice of the child controls.
    #[must_use]
    pub fn controls(&self) -> &[Control] {
        match self {
            FormRoot::Form(f) => &f.controls,
            FormRoot::MDIForm(m) => &m.controls,
            FormRoot::UserControl(u) => &u.controls,
            FormRoot::PropertyPage(p) => &p.controls,
        }
    }

    /// Get a mutable reference to child controls.
    ///
    /// # Returns
    ///
    /// A mutable reference to the vector of child controls.
    #[must_use]
    pub fn controls_mut(&mut self) -> &mut Vec<Control> {
        match self {
            FormRoot::Form(f) => &mut f.controls,
            FormRoot::MDIForm(m) => &mut m.controls,
            FormRoot::UserControl(u) => &mut u.controls,
            FormRoot::PropertyPage(p) => &mut p.controls,
        }
    }

    /// Get a reference to menus.
    ///
    /// # Returns
    ///
    /// A slice of menu controls.
    #[must_use]
    pub fn menus(&self) -> &[MenuControl] {
        match self {
            FormRoot::Form(f) => &f.menus,
            FormRoot::MDIForm(m) => &m.menus,
            FormRoot::UserControl(u) => &u.menus,
            FormRoot::PropertyPage(p) => &p.menus,
        }
    }

    /// Check if this is a standard `Form` (not an `MDIForm`).
    ///
    /// # Returns
    ///
    /// `true` if this is a `FormRoot::Form`, `false` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// use vb6parse::language::{FormRoot, Form};
    /// use vb6parse::language::FormProperties;
    ///
    /// let form = Form {
    ///     name: "Form1".to_string(),
    ///     tag: String::new(),
    ///     index: 0,
    ///     properties: FormProperties::default(),
    ///     controls: Vec::new(),
    ///     menus: Vec::new(),
    /// };
    ///
    /// let root = FormRoot::Form(form);
    /// assert!(root.is_form());
    /// assert!(!root.is_mdi_form());
    /// ```
    #[must_use]
    pub fn is_form(&self) -> bool {
        matches!(self, FormRoot::Form(_))
    }

    /// Check if this is an `MDIForm`.
    ///
    /// # Returns
    ///
    /// `true` if this is a `FormRoot::MDIForm`, `false` otherwise.
    #[must_use]
    pub fn is_mdi_form(&self) -> bool {
        matches!(self, FormRoot::MDIForm(_))
    }

    /// Check if this is a `UserControl`.
    ///
    /// # Returns
    ///
    /// `true` if this is a `FormRoot::UserControl`, `false` otherwise.
    #[must_use]
    pub fn is_user_control(&self) -> bool {
        matches!(self, FormRoot::UserControl(_))
    }

    /// Check if this is a `PropertyPage`.
    ///
    /// # Returns
    ///
    /// `true` if this is a `FormRoot::PropertyPage`, `false` otherwise.
    #[must_use]
    pub fn is_property_page(&self) -> bool {
        matches!(self, FormRoot::PropertyPage(_))
    }
}

impl Display for FormRoot {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            FormRoot::Form(form) => write!(f, "Form: {}", form.name),
            FormRoot::MDIForm(mdi_form) => write!(f, "MDIForm: {}", mdi_form.name),
            FormRoot::UserControl(user_control) => {
                write!(f, "UserControl: {}", user_control.name)
            }
            FormRoot::PropertyPage(property_page) => {
                write!(f, "PropertyPage: {}", property_page.name)
            }
        }
    }
}

/// A standard VB6 Form with its controls and menus.
///
/// This represents a complete VB6 form, including its properties, child controls,
/// and menu structure. Forms are the primary container for UI elements in VB6
/// applications.
///
/// # Examples
///
/// ```
/// use vb6parse::language::{Form, FormProperties};
///
/// let form = Form {
///     name: "MainForm".to_string(),
///     tag: String::new(),
///     index: 0,
///     properties: FormProperties::default(),
///     controls: Vec::new(),
///     menus: Vec::new(),
/// };
///
/// assert_eq!(form.name, "MainForm");
/// assert_eq!(form.controls.len(), 0);
/// ```
#[derive(Debug, PartialEq, Clone, Serialize)]
pub struct Form {
    /// Form name (from Begin statement or `VB_Name` attribute).
    pub name: String,
    /// Tag value (arbitrary string data associated with the form).
    pub tag: String,
    /// Form index (typically 0 for top-level forms).
    pub index: i32,
    /// Form-specific properties (caption, size, colors, etc.).
    pub properties: FormProperties,
    /// Child controls contained in the form.
    pub controls: Vec<Control>,
    /// Form menus.
    pub menus: Vec<MenuControl>,
}

impl Display for Form {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Form: {} ({} controls, {} menus)",
            self.name,
            self.controls.len(),
            self.menus.len()
        )
    }
}

/// An MDI (Multi-Document Interface) Form with its controls and menus.
///
/// MDI forms are special container forms that can host multiple child forms
/// (MDI child forms). They provide a framework for applications that work with
/// multiple documents simultaneously.
///
/// # Examples
///
/// ```
/// use vb6parse::language::{MDIForm, MDIFormProperties};
///
/// let mdi_form = MDIForm {
///     name: "MDIMain".to_string(),
///     tag: String::new(),
///     index: 0,
///     properties: MDIFormProperties::default(),
///     controls: Vec::new(),
///     menus: Vec::new(),
/// };
///
/// assert_eq!(mdi_form.name, "MDIMain");
/// assert_eq!(mdi_form.controls.len(), 0);
/// ```
#[derive(Debug, PartialEq, Clone, Serialize)]
pub struct MDIForm {
    /// MDI Form name (from Begin statement or `VB_Name` attribute).
    pub name: String,
    /// Tag value (arbitrary string data associated with the form).
    pub tag: String,
    /// Form index (typically 0).
    pub index: i32,
    /// MDI Form-specific properties (caption, size, colors, etc.).
    pub properties: MDIFormProperties,
    /// Child controls contained in the MDI form.
    pub controls: Vec<Control>,
    /// MDI Form menus.
    pub menus: Vec<MenuControl>,
}

impl Display for MDIForm {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "MDIForm: {} ({} controls, {} menus)",
            self.name,
            self.controls.len(),
            self.menus.len()
        )
    }
}

/// A VB6 user control (`VB.UserControl`, the root of a `.ctl` file) with its controls.
///
/// The properties of the root are kept as raw name and value pairs, like
/// those of a [`ControlKind::Custom`](super::ControlKind::Custom) control.
#[derive(Debug, PartialEq, Clone, Serialize)]
pub struct UserControl {
    /// Name (from the `Begin` statement).
    pub name: String,
    /// Tag value.
    pub tag: String,
    /// Index (typically 0).
    pub index: i32,
    /// Properties of the root, by name.
    pub properties: CustomControlProperties,
    /// Property groups (`BeginProperty ... EndProperty`) of the root.
    pub property_groups: Vec<PropertyGroup>,
    /// Child controls.
    pub controls: Vec<Control>,
    /// Menus.
    pub menus: Vec<MenuControl>,
}

impl Display for UserControl {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "UserControl: {} ({} controls, {} menus)",
            self.name,
            self.controls.len(),
            self.menus.len()
        )
    }
}

/// A VB6 property page (`VB.PropertyPage`, the root of a `.pag` file) with its controls.
///
/// The properties of the root are kept as raw name and value pairs, like
/// those of a [`ControlKind::Custom`](super::ControlKind::Custom) control.
#[derive(Debug, PartialEq, Clone, Serialize)]
pub struct PropertyPage {
    /// Name (from the `Begin` statement).
    pub name: String,
    /// Tag value.
    pub tag: String,
    /// Index (typically 0).
    pub index: i32,
    /// Properties of the root, by name.
    pub properties: CustomControlProperties,
    /// Property groups (`BeginProperty ... EndProperty`) of the root.
    pub property_groups: Vec<PropertyGroup>,
    /// Child controls.
    pub controls: Vec<Control>,
    /// Menus.
    pub menus: Vec<MenuControl>,
}

impl Display for PropertyPage {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "PropertyPage: {} ({} controls, {} menus)",
            self.name,
            self.controls.len(),
            self.menus.len()
        )
    }
}
