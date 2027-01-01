//! # LibraryMountain::Binary::Host::SingleInstance::Deliver::Pending: pending target queue
//!
//! ## Contract
//!
//! - `Static`: `OnceLock<Mutex<Vec<Target>>>` holding targets queued before the
//!   workbench is Restored.
//!
//! ## Limits
//!
//! - In-memory only; drained by `Start::Fn`.

pub(super) static Static: OnceLock<Mutex<Vec<Target>>> = OnceLock::new();

use std::sync::OnceLock;

use parking_lot::Mutex;

use crate::Binary::Host::DeepLink::Parse::Target::Enum as Target;
