//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Navigation::Definitions: definition and reference providers
//!
//! Router for the definition, declaration, type-definition, implementation and
//! reference providers; each child owns one operation.

/// ProvideDefinition.
#[path = "ProvideDefinition.rs"]
pub mod ProvideDefinition;

/// ProvideDeclaration.
#[path = "ProvideDeclaration.rs"]
pub mod ProvideDeclaration;

/// ProvideTypeDefinition.
#[path = "ProvideTypeDefinition.rs"]
pub mod ProvideTypeDefinition;

/// ProvideImplementation.
#[path = "ProvideImplementation.rs"]
pub mod ProvideImplementation;

/// ProvideReferences.
#[path = "ProvideReferences.rs"]
pub mod ProvideReferences;
