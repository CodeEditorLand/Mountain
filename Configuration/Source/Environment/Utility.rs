//! # Mountain::Environment::Utility: cross-cutting provider utilities
//!
//! ## What this is
//!
//! Utilities shared by every `Environment` provider: `EnhanceShellEnvironment`
//! (env for PTY spawns), `GlobPattern`, `TextEdit`, `ErrorMapping`,
//! `LanguageDetection`, `PathSecurity` (workspace-trust validation),
//! `PercentDecode` (single `%XX` URI-path decoder), `ProcessMetrics` (process
//! memory/CPU sampling), `URIParsing` and `WhenClause`; callers spell the full
//! path, no `pub use`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   utilities.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Appends environment variables for extension contributions before PTY spawns.
pub mod EnhanceShellEnvironment;

/// Matches file paths against glob patterns with brace expansion support.
pub mod GlobPattern;

/// Applies text edits (insert, replace, delete) to a string buffer.
pub mod TextEdit;

/// Decodes `%XX` percent-encoded sequences in URI paths (UTF-8 aware).
pub mod PercentDecode;

/// Samples the running process's memory and CPU share.
pub mod ProcessMetrics;

/// Converts Common/Internal errors to `Error::Common::Enum` for provider return
/// types.
pub mod ErrorMapping;

/// Detects language identifiers from file extensions and shebang lines.
pub mod LanguageDetection;

/// Validates file paths against workspace-trust security policies.
pub mod PathSecurity;

/// Parses and constructs file, folder, and web URIs for provider interfaces.
pub mod URIParsing;

/// Evaluates `when` clause context-key expressions for command enablement.
pub mod WhenClause;
