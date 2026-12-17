//! # Mountain::IPC::WindServiceHandlers::Utilities::RecentlyOpened
//!
//! ## What this is
//!
//! Recently-opened workspaces/files persistence; it declares `Mutate`, `Path`
//! and `Read` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   persistence.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Mutate;

pub mod Path;

pub mod Read;
