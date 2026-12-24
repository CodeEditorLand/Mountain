//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::Diffs: custom editor diff and reveal
//!
//! Router for the diff, outline and reveal methods; each child owns one method.

#[path = "ResolveCustomEditorInlineDiff.rs"]
pub mod ResolveCustomEditorInlineDiff;

#[path = "ResolveCustomEditorSideBySideDiff.rs"]
pub mod ResolveCustomEditorSideBySideDiff;

#[path = "ResolveCustomEditorOutline.rs"]
pub mod ResolveCustomEditorOutline;

#[path = "RevealCustomEditorOutlineSymbol.rs"]
pub mod RevealCustomEditorOutlineSymbol;

#[path = "RevealCustomTextEditorRange.rs"]
pub mod RevealCustomTextEditorRange;
