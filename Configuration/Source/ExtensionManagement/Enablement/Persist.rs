//! # LibraryMountain::ExtensionManagement::Enablement::Persist: list persistence
//!
//! ## Contract
//!
//! - `SetDisabled::Fn`: persists the disabled list globally.
//! - `SetDisabledScoped::Fn`: persists the disabled list for one scope.
//! - `SetEnabledScoped::Fn`: persists the enabled override list for one scope.
//! - `SetScoped::Fn`: shared writer for one storage key and scope.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each function.

/// Persists the disabled list globally.
pub mod SetDisabled;

/// Persists the disabled list for one scope.
pub mod SetDisabledScoped;

/// Persists the enabled override list for one scope.
pub mod SetEnabledScoped;

/// Shared writer for one storage key and scope.
pub mod SetScoped;
