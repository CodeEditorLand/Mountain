//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Navigation: navigation providers
//!
//! ## Contract
//!
//! - Declares the `Navigation` language-feature provider operations under the
//!   `Definitions` and `Rename` categories: `ProvideDefinition`,
//!   `ProvideDeclaration`, `ProvideTypeDefinition`, `ProvideImplementation`,
//!   `ProvideReferences`, `ProvideRenameEdits`,
//!   `ProvideCallHierarchyIncomingCalls`, `ProvideCallHierarchyOutgoingCalls`,
//!   `ProvideTypeHierarchySubtypes`, `ProvideTypeHierarchySupertypes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.
//!
//! ## Categories
//!
//! - `Definitions` groups the definition, declaration, type-definition,
//!   implementation and reference providers: `ProvideDefinition`,
//!   `ProvideDeclaration`, `ProvideTypeDefinition`, `ProvideImplementation` and
//!   `ProvideReferences`.
//! - `Rename` groups the rename and call/type hierarchy providers:
//!   `ProvideRenameEdits`, `ProvideCallHierarchyIncomingCalls`,
//!   `ProvideCallHierarchyOutgoingCalls`, `ProvideTypeHierarchySubtypes` and
//!   `ProvideTypeHierarchySupertypes`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Navigation::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Navigation/Definitions.rs"]
pub mod Definitions;

#[path = "Navigation/Rename.rs"]
pub mod Rename;

pub use Definitions::*;

pub use Rename::*;
