//! # Mountain::IPC::WindServiceHandlers::Extensions: extension queries
//!
//! ## What this is
//!
//! Extension-management handlers querying the scanner's registry:
//! `ExtensionsGetInstalled` (`ILocalExtension`-shaped list with optional type
//! filter, boot-race poll ≤5 s and manifest skeleton fix),
//! `ExtensionsGetAll` (raw manifests), `ExtensionsGet` (single by
//! `<publisher>.<name>`), `ExtensionsIsActive` (scanned-and-present predicate
//! pending Cocoon's activation table) and `ExtensionsRouter`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   queries.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ExtensionsGet;

pub mod ExtensionsGetAll;

pub mod ExtensionsGetInstalled;

pub mod ExtensionsIsActive;

pub mod ExtensionsRouter;
