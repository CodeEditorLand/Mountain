//! # Gate::Tier: the baked shim level
//!
//! ## What this is
//!
//! `TierShim` as the build script baked it: `None`, `Proxy`, `Replace`, `Own`
//! or `Preempt`.
//!
//! ## What it refuses
//!
//! - A runtime override: the value is `env!`, resolved at compile time, so a
//!   build cannot behave differently from the tier it declared.

pub(crate) const Const:&str = env!("TierShim");
