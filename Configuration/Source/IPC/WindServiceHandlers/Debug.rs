//! # Mountain::IPC::WindServiceHandlers::Debug: debug handler router
//!
//! ## What this is
//!
//! Declaration file for the Wind debug command handlers; it declares `Router`
//! and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Router` owns dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Router;
