//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::Registration: registry registration leaves
//!
//! Router for the provider registration and unregistration leaves; each child
//! owns one operation.

/// Register.
#[path = "Register.rs"]
pub mod Register;

/// RegisterWithExtension.
#[path = "RegisterWithExtension.rs"]
pub mod RegisterWithExtension;

/// ValidScheme.
#[path = "ValidScheme.rs"]
pub mod ValidScheme;

/// UnregisterByHandle.
#[path = "UnregisterByHandle.rs"]
pub mod UnregisterByHandle;

/// UnregisterByScheme.
#[path = "UnregisterByScheme.rs"]
pub mod UnregisterByScheme;
