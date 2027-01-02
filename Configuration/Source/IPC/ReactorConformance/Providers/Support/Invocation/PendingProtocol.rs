//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::Invocation::PendingProtocol: pending fake protocol invoker with drop flag
//!
//! ## Contract
//!
//! - `Fn(Dropped)` builds a `ProtocolInvoker` whose future arms a
//!   `DropFlag::Struct` for `Dropped` and awaits `std::future::pending`, so
//!   it never settles.
//!
//! ## Limits
//!
//! - Used to observe cooperative drop; it signals no start and never
//!   produces a value.

/// Pending protocol invoker that flags its drop and never settles.
pub fn Fn(Dropped: Arc<AtomicBool>) -> ProtocolInvoker {
	Arc::new(move |_invocation:ProtocolInvocation| -> InvokerFuture {
		let Dropped = Dropped.clone();

		Box::pin(async move {
			let _Guard = DropFlag::Struct(Dropped);

			std::future::pending::<Result<Value, ProviderError>>().await
		})
	})
}

use std::sync::{
	Arc,
	atomic::AtomicBool,
};

use serde_json::Value;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Invocation::{
		InvokerFuture,
		ProtocolInvocation,
		ProtocolInvoker,
	},
	Outcome::ProviderError,
};
use crate::IPC::ReactorConformance::Providers::Support::DropFlag;
