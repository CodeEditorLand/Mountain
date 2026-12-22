//! # LibraryMountain::IPC::WindServiceHandlers::Git: local Git wire handlers
//!
//! ## Contract
//!
//! - `MUST` declare the Git handler children (`HandleCancel`, `HandleCheckout`,
//!   `HandleClone`, `HandleExec`, `HandleFetch`, `HandleIsAvailable`,
//!   `HandlePull`, `HandlePush`, `HandleRevListCount`, `HandleRevParse`,
//!   `Router`) and the crate-private `Shared` utilities.
//! - `MUST NOT` hold a definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Router` owns dispatch and each
//!   `Handle*` child owns one operation.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod HandleCancel;

pub mod HandleCheckout;

pub mod HandleClone;

pub mod HandleExec;

pub mod HandleFetch;

pub mod HandleIsAvailable;

pub mod HandlePull;

pub mod HandlePush;

pub mod HandleRevListCount;

pub mod HandleRevParse;

pub mod Router;

pub(crate) mod Shared;
