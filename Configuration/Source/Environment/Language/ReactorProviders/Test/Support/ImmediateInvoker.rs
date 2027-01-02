//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Support::ImmediateInvoker: Immediate_Invoker

/// Invoker returning `value` immediately.
pub fn Fn(value: Value) -> Invoker {
	Arc::new(move |_invocation: Invocation| -> InvokerFuture {
		let value = value.clone();

		Box::pin(async move { Ok(value) })
	})
}

use std::sync::Arc;

use serde_json::Value;

use crate::Environment::Language::ReactorProviders::Proactor::Invocation::{
	Invocation,
	Invoker,
	InvokerFuture,
};
