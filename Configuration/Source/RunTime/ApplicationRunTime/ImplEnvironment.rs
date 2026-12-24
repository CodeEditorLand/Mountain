//! # LibraryMountain::RunTime::ApplicationRunTime::ImplEnvironment: environment marker
//!
//! ## Contract
//!
//! - Empty `Environment::Trait` marker impl for `Struct`.
//!
//! ## Limits
//!
//! - Adds no behavior; the capability methods live in `ImplHas`.

use Common::Environment;

use super::Struct;

impl Environment::Trait for Struct {}
