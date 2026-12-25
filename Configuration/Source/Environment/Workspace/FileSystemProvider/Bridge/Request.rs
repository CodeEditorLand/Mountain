//! # Request: request leaves
//!
//! ## Contract
//!
//! - Declares the `Request` leaves: `Send`, `RegistrationFor`,
//!   `RequireWritable`, `EnsureParentDirectory`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Send.
pub mod Send;

/// RegistrationFor.
pub mod RegistrationFor;

/// RequireWritable.
pub mod RequireWritable;

/// EnsureParentDirectory.
pub mod EnsureParentDirectory;
