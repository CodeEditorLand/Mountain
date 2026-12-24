//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::Calls: custom editor state and validation
//!
//! Router for the state, validation and proxy operations; each child owns one
//! operation.

#[path = "NewDocumentState.rs"]
pub mod NewDocumentState;

#[path = "NormalizeCustomEditorInitData.rs"]
pub mod NormalizeCustomEditorInitData;

#[path = "ProxyCustomEditor.rs"]
pub mod ProxyCustomEditor;

#[path = "ValidateCustomEditorCall.rs"]
pub mod ValidateCustomEditorCall;

#[path = "EmitSky.rs"]
pub mod EmitSky;
