//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Support: private child modules

/// Registers and unregisters language providers.
#[path = "Registration.rs"]
pub(super) mod Registration;

/// Dispatches each LSP feature method to its child module.
#[path = "FeatureMethods.rs"]
pub(crate) mod FeatureMethods;

#[cfg(test)]
#[path = "Test.rs"]
pub(super) mod Test;
