//! # LibraryMountain::IPC::Generated: generated IPC registry tables
//!
//! ## Contract
//!
//! - Declares the Maintain Codegen Sync tables written into `IPC/Generated/`:
//!   `HandlerRegistry` (one row per Mountain IPC handler export) and
//!   `DiscardVocabulary` (one row per intentional null acknowledgement).
//! - `MUST NOT` edit the child tables by hand: `Maintain Codegen Sync` owns
//!   their contents; this index only absorbs the generated files into the
//!   Mountain module tree so they are compiled and reachable.
//! - `MUST` declare every `.rs` file under `IPC/Generated/`; the Maintain
//!   handler-registry guard checks this index against the directory.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the generated children own the
//!   rows and their packed columns.

/// Generated handler registry rows for the Mountain IPC handler tree.
pub mod HandlerRegistry;

/// Generated intentional null-acknowledgement vocabulary rows.
pub mod DiscardVocabulary;
