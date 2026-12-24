//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Navigation::Rename: rename and hierarchy providers
//!
//! Router for the rename and call/type hierarchy providers; each child owns one
//! operation.

/// ProvideRenameEdits.
#[path = "ProvideRenameEdits.rs"]
pub mod ProvideRenameEdits;

/// ProvideCallHierarchyIncomingCalls.
#[path = "ProvideCallHierarchyIncomingCalls.rs"]
pub mod ProvideCallHierarchyIncomingCalls;

/// ProvideCallHierarchyOutgoingCalls.
#[path = "ProvideCallHierarchyOutgoingCalls.rs"]
pub mod ProvideCallHierarchyOutgoingCalls;

/// ProvideTypeHierarchySubtypes.
#[path = "ProvideTypeHierarchySubtypes.rs"]
pub mod ProvideTypeHierarchySubtypes;

/// ProvideTypeHierarchySupertypes.
#[path = "ProvideTypeHierarchySupertypes.rs"]
pub mod ProvideTypeHierarchySupertypes;
