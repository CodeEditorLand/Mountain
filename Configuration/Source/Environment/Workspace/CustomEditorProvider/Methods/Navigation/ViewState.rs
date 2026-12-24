//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::ViewState: custom text editor view state
//!
//! Router for the custom-text-editor view-state and navigation methods; each
//! child owns one method.

#[path = "CaptureCustomTextEditorViewState.rs"]
pub mod CaptureCustomTextEditorViewState;

#[path = "ReleaseCustomTextEditorViewState.rs"]
pub mod ReleaseCustomTextEditorViewState;

#[path = "RestoreCustomTextEditorViewState.rs"]
pub mod RestoreCustomTextEditorViewState;

#[path = "DisposeCustomTextEditorNavigation.rs"]
pub mod DisposeCustomTextEditorNavigation;

#[path = "ResolveCustomTextEditorNavigation.rs"]
pub mod ResolveCustomTextEditorNavigation;
