//! # Mountain::IPC::WindServiceHandlers::Search: search handlers
//!
//! ## What this is
//!
//! Declaration file for the Wind search handlers; it declares `FindFiles`,
//! `FindInFiles` and `SearchRouter` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `SearchRouter` owns
//!   dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FindFiles;

pub mod FindInFiles;

pub mod SearchRouter;
