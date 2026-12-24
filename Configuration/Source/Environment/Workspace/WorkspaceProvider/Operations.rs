//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Operations: workspace operation categories
//!
//! ## Categories
//!
//! - `Edits` groups the workspace edit leaves: `ApplyEditsToDisk`,
//!   `WillWorkspaceEditOf` and `WillUriStringOf`.
//! - `Timeouts` groups the workspace operation timeout and grace constants:
//!   `CanonicalUriRequestTimeoutMilliseconds`,
//!   `DefaultEditSessionIdentityTimeoutMilliseconds`,
//!   `DefaultWillFileOperationTimeoutMilliseconds`,
//!   `EditSessionIdentityRequestTimeoutMilliseconds`,
//!   `EditSessionIdentityTransportGraceMilliseconds` and
//!   `WillFileOperationTransportGraceMilliseconds`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Operations::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Edits;

pub mod Timeouts;

pub use Edits::*;

pub use Timeouts::*;
