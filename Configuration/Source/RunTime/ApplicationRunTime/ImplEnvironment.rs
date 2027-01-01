//! # LibraryMountain::RunTime::ApplicationRunTime::ImplEnvironment: environment marker
//!
//! ## Contract
//!
//! - Empty `Environment::RuntimeEnvironment` marker impl for `Struct`.
//!
//! ## Limits
//!
//! - Adds no behavior; the capability methods live in `ImplHas`.

impl Environment::RuntimeEnvironment for RunTimeApplicationRunTime {}

use Common::Environment;

use super::RunTimeApplicationRunTime;
