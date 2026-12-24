//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation: custom editor navigation
//!
//! ## Categories
//!
//! - `ViewState` groups the custom-text-editor view-state and navigation
//!   methods: `CaptureCustomTextEditorViewState`,
//!   `ReleaseCustomTextEditorViewState`,
//!   `RestoreCustomTextEditorViewState`,
//!   `DisposeCustomTextEditorNavigation` and
//!   `ResolveCustomTextEditorNavigation`.
//! - `Diffs` groups the diff, outline and reveal methods:
//!   `ResolveCustomEditorInlineDiff`, `ResolveCustomEditorSideBySideDiff`,
//!   `ResolveCustomEditorOutline`, `RevealCustomEditorOutlineSymbol` and
//!   `RevealCustomTextEditorRange`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Navigation::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod ViewState;

pub mod Diffs;

pub use ViewState::*;

pub use Diffs::*;
