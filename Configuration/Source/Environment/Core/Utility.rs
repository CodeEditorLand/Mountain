//! # LibraryMountain::Environment::Core::Utility: cross-cutting provider utilities
//!
//! ## Contract
//!
//! - Schema index: declares the child utility modules; holds no definition of
//!   its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its utility.
//! - VS Code-mirror helpers live under `VSCode`, not here: when-clause parsing
//!   (`ContextKeyExpr/deserialize`), text position-offset helpers
//!   (`PositionOffsetTransformer/getOffset`), `%XX` decoding
//!   (`URI/percentDecode`), wire URI parsing (`URI/from`), glob-pattern wire
//!   extraction (`GlobPattern/to`) and the extension-to-language map
//!   (`LanguageDetectionService/getLanguageId`).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Repairs the process environment from the user's shell before child
/// processes spawn.
pub mod EnhanceShellEnvironment;

/// Samples the running process's memory and CPU share.
pub mod ProcessMetrics;

/// Locks a `parking_lot::Mutex` and runs a closure with the guard.
pub mod ErrorMapping;

/// Validates file paths against workspace-trust security policies.
pub mod PathSecurity;
