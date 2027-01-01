//! # CreateEffectForRequest::MainThread::Families::MainThreadTesting: testing cancel family
//!
//! ## Contract
//!
//! - Declares the testing family leaves: `Matches::Fn` (method predicate) and
//!   `CreateEffect::Fn` (effect constructor).
//! - `Matches::Fn(&str) -> bool`: true only for the live standalone Mountain
//!   cancel command `cancelExtensionTestRun`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the `cancelExtensionTestRun` effect and returns `None`
//!   for every other method.
//!
//! ## Limits
//!
//! - This router holds no logic; `Matches` owns the live claimed set and
//!   `CreateEffect` owns the cancel state, fan-out and error behavior.
//! - Every other testing arm was refused by the generated MainThread ownership
//!   gate and deleted with its EffectClaims rows; the testing state lives in
//!   `ApplicationState.Feature.MainThread.Testing` and
//!   `Environment::TestProvider`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Testing family method predicate.
#[path = "MainThreadTesting/Matches.rs"]
pub mod Matches;

/// Testing family effect constructor.
#[path = "MainThreadTesting/CreateEffect.rs"]
pub mod CreateEffect;
