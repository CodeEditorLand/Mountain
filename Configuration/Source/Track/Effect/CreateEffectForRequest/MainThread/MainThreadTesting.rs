//! # CreateEffectForRequest::MainThread::Families::MainThreadTesting: stateful testing family
//!
//! ## Contract
//!
//! - Declares the testing family leaves: `Matches::Fn` (method predicate),
//!   `CreateEffect::Fn` (effect constructor) and the private `StateName::Fn`
//!   helper; this file holds no definition of its own.
//! - `Matches::Fn(&str) -> bool`: true for the MainThread testing methods; the
//!   claimed set is documented on `Matches`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set. The state, Sky/Cocoon fan-out and limit
//!   contract is documented on `CreateEffect`.
//!
//! ## Limits
//!
//! - This router holds no logic; `Matches` owns the claimed set and
//!   `CreateEffect` owns the state, fan-out and error behavior.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Testing family method predicate.
#[path = "MainThreadTesting/Matches.rs"]
pub mod Matches;

/// Testing family effect constructor.
#[path = "MainThreadTesting/CreateEffect.rs"]
pub mod CreateEffect;

/// Test result state name mapping.
#[path = "MainThreadTesting/StateName.rs"]
mod StateName;
