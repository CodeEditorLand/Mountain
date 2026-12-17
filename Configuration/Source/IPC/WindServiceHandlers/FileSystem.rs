//! # Mountain::IPC::WindServiceHandlers::FileSystem: FS handler tiers
//!
//! ## What this is
//!
//! FileSystem atoms in two tiers: `Managed` (legacy handlers routing through
//! `FileSystemReader`/`FileSystemWriter` traits on the Application RunTime;
//! only binary read/write are wired into dispatch today) and `Native`
//! (URI-aware direct `tokio::fs` handlers called by Wind/Sky via `file:*`
//! channels). No `pub use`: call sites qualify through `Managed::<Atom>` or
//! `Native::<Atom>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own file
//!   I/O.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Managed;

pub mod Native;
