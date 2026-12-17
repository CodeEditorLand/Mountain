//! # Mountain::IPC::WindServiceHandlers::Label: label handler router
//!
//! ## What this is
//!
//! Declaration file for the Wind label command handlers, delegating to the
//! Navigation module's label atoms; it declares `LabelRouter` and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `LabelRouter` owns
//!   dispatch.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod LabelRouter;
