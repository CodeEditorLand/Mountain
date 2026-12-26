//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle: Handle handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Categories
//!
//! - `Read` groups the read-only handlers: `HandleIsAvailable`,
//!   `HandleRevListCount` and `HandleRevParse`.
//! - `Write` groups the state-changing handlers: `HandleCancel`,
//!   `HandleCheckout`, `HandleClone`, `HandleExec`, `HandleFetch`, `HandlePull`
//!   and `HandlePush`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Handle::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Read;

pub mod Write;

pub use Read::*;

pub use Write::*;
