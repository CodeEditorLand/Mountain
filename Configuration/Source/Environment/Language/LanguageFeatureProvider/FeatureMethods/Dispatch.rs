//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch: provider dispatch
//!
//! ## Contract
//!
//! - Declares the dispatch helpers: `Forward`, `InvokeProvider`, `InvokeProviderMethod`, `Hierarchy`, `Resolve`, `Wire`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.
//!
//! Schema index: this file declares its children and holds no definition of its own.

/// Forward.
pub mod Forward;

/// InvokeProvider.
pub mod InvokeProvider;

/// InvokeProviderMethod.
pub mod InvokeProviderMethod;

/// Hierarchy.
pub mod Hierarchy;

/// Resolve.
pub mod Resolve;

/// Wire.
pub mod Wire;
