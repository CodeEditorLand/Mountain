//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::Write: state-changing Handle handlers
//!
//! Router for the state-changing handler children; each child owns one handler.

#[path = "HandleCancel.rs"]
pub mod HandleCancel;

#[path = "HandleCheckout.rs"]
pub mod HandleCheckout;

#[path = "HandleClone.rs"]
pub mod HandleClone;

#[path = "HandleExec.rs"]
pub mod HandleExec;

#[path = "HandleFetch.rs"]
pub mod HandleFetch;

#[path = "HandlePull.rs"]
pub mod HandlePull;

#[path = "HandlePush.rs"]
pub mod HandlePush;
