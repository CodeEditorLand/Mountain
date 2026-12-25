//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Operations::Timeouts: workspace operation timeout leaves
//!
//! Router for the workspace operation timeout and grace constants; each child
//! owns one constant.

/// CanonicalURIRequestTimeoutMilliseconds.
#[path = "CanonicalURIRequestTimeoutMilliseconds.rs"]
pub mod CanonicalURIRequestTimeoutMilliseconds;

/// DefaultEditSessionIdentityTimeoutMilliseconds.
#[path = "DefaultEditSessionIdentityTimeoutMilliseconds.rs"]
pub mod DefaultEditSessionIdentityTimeoutMilliseconds;

/// DefaultWillFileOperationTimeoutMilliseconds.
#[path = "DefaultWillFileOperationTimeoutMilliseconds.rs"]
pub mod DefaultWillFileOperationTimeoutMilliseconds;

/// EditSessionIdentityRequestTimeoutMilliseconds.
#[path = "EditSessionIdentityRequestTimeoutMilliseconds.rs"]
pub mod EditSessionIdentityRequestTimeoutMilliseconds;

/// EditSessionIdentityTransportGraceMilliseconds.
#[path = "EditSessionIdentityTransportGraceMilliseconds.rs"]
pub mod EditSessionIdentityTransportGraceMilliseconds;

/// WillFileOperationTransportGraceMilliseconds.
#[path = "WillFileOperationTransportGraceMilliseconds.rs"]
pub mod WillFileOperationTransportGraceMilliseconds;
