//! # LibraryMountain::Environment::Utility: cross-cutting provider utilities
//!
//! ## Contract
//!
//! - Schema index: declares the child utility modules; holds no definition of
//!   its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its utility.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Repairs the process environment from the user's shell before child
/// processes spawn.
pub mod EnhanceShellEnvironment;

/// Matches file paths against glob patterns with brace expansion support.
pub mod GlobPattern;

/// Computes line-start byte offsets and resolves UTF-16 positions to byte
/// offsets.
pub mod TextEdit;

/// Decodes `%XX` percent-encoded sequences in URI paths (UTF-8 aware).
pub mod PercentDecode;

/// Samples the running process's memory and CPU share.
pub mod ProcessMetrics;

/// Locks a `parking_lot::Mutex` and runs a closure with the guard.
pub mod ErrorMapping;

/// Detects language identifiers from file extensions.
pub mod LanguageDetection;

/// Validates file paths against workspace-trust security policies.
pub mod PathSecurity;

/// Parses and constructs file, folder, and web URIs for provider interfaces.
pub mod URIParsing;

/// Evaluates `when` clause context-key expressions for command enablement.
pub mod WhenClause;
