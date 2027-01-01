//! # LibraryMountain::Track::Effect::MappedEffectType: boxed effect type and macro
//!
//! ## Contract
//!
//! - `MappedEffect::MappedEffectTypeMappedEffect`: boxed
//!   `FnOnce(Arc<ApplicationRunTime>) -> Pin<Box<dyn Future<Output =
//!   Result<Value, String>> + Send>> + Send`.
//! - `effect!(<run_time>, { <body> })`: wraps an async body into
//!   `Some(Ok(Box::new(effect) as
//!   MappedEffect::MappedEffectTypeMappedEffect))`, binding `$run_time` to the
//!   `Arc<ApplicationRunTime>`.
//! - `MUST` keep every effect's output `Result<Value, String>` for IPC
//!   compatibility.
//!
//! ## Limits
//!
//! - Does not catch panics or convert errors; each body chooses its own
//!   `Result`.
//! - Does not clone `run_time`; the closure consumes the `Arc`.
//!
//! Cohesive mechanism: `MappedEffect::MappedEffectTypeMappedEffect` and
//! `effect!` define the one closure shape every domain constructor returns.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The boxed, runnable effect type alias.
pub mod MappedEffect;

/// The `effect!` closure macro.
#[macro_use]
pub mod Effect;
