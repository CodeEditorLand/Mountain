//! # Reporter::Alert::Threshold: the alert score
//!
//! ## What this is
//!
//! The health score below which `Reporter::Emit::Alert` raises
//! `ipc-health-alert`. Two readers (`Reporter::Check::Health` and
//! `Reporter::Emit::Alert`) share it, so the value has its own address.
//!
//! ## What it refuses
//!
//! - A second copy of the number beside either reader.

pub(crate) const Const:f64 = 70.0;
