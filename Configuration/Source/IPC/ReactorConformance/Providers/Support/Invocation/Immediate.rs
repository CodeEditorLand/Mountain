//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::Invocation::Immediate: immediate fake invoker
//!
//! ## Contract
//!
//! - `Fn(Value)` builds an `Invoker` that ignores the invocation and resolves
//!   immediately with a clone of `Value`.
//!
//! ## Limits
//!
//! - Never fails and performs no work; it only supplies a deterministic
//!   reply.

/// Invoker returning `Value` immediately.
pub fn Fn(Value: Value) -> Invoker {
	Arc::new(move |_invocation:Invocation| -> InvokerFuture {
		let Value = Value.clone();

		Box::pin(async move { Ok(Value) })
	})
}

use std::sync::Arc;

use serde_json::Value;

use crate::Environment::Language::ReactorProviders::Proactor::Invocation::{
	Invocation,
	Invoker,
	InvokerFuture,
};
