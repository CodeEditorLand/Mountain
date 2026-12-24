//! # LibraryMountain::Command::SourceControlManagement::Support::RepositoryCwd: resolves the working directory for SCM git subprocesses
//!
//! ## Contract
//!
//! - `Cwd::Fn(State) -> Result<String, String>`: resolves the working directory
//!   with no `RootURI`, so the first workspace folder is chosen.
//! - `Resolve::Fn(State, RootURI) -> Result<String, String>`: returns the local
//!   path of the first workspace folder whose file path and `RootURI` file path
//!   contain one another (either direction), else the first workspace folder.
//! - Refuses a missing workspace folder list or a chosen folder whose URI is
//!   not a file URI with `"No workspace folder open - SCM commands require a
//!   repository root"` (mechanism: `Result` from `ok_or_else` over
//!   `to_file_path`).
//!
//! ## Limits
//!
//! - `Cwd::Fn` never supplies a `RootURI`; a provider's own root is not
//!   consulted, so a multi-root workspace always runs git in the first folder.
//! - Path containment is a plain `starts_with` on file paths, not a canonical
//!   or symlink-resolved comparison.
//! - A `RootURI` that is not a file URI matches no folder and falls back to the
//!   first folder instead of refusing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Working-directory resolution using the first workspace folder.
pub mod Cwd;

/// Working-directory resolution preferring a matching workspace folder.
pub mod Resolve;
