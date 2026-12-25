//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch: provider dispatch
//!
//! ## Contract
//!
//! - Declares the dispatch helpers: `Forward`, `InvokeProvider`,
//!   `InvokeProviderMethod`, `Hierarchy`, `Resolve`, `Wire`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Forward.
#[path = "Dispatch/Forward.rs"]
pub mod Forward;

/// InvokeProvider.
#[path = "Dispatch/InvokeProvider.rs"]
pub mod InvokeProvider;

/// InvokeProviderMethod.
#[path = "Dispatch/InvokeProviderMethod.rs"]
pub mod InvokeProviderMethod;

/// Hierarchy.
#[path = "Dispatch/Hierarchy.rs"]
pub mod Hierarchy;

/// Resolve.
#[path = "Dispatch/Resolve.rs"]
pub mod Resolve;

/// Wire.
#[path = "Dispatch/Wire.rs"]
pub mod Wire;
