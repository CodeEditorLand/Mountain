//! # LibraryMountain::Binary::Host::SingleInstance::Deliver::Started: flusher started flag
//!
//! ## Contract
//!
//! - `Static`: `AtomicBool` set once when the background flusher starts.
//!
//! ## Limits
//!
//! - Process-wide; never reset.

pub(super) static Static: AtomicBool = AtomicBool::new(false);

use std::sync::atomic::AtomicBool;
