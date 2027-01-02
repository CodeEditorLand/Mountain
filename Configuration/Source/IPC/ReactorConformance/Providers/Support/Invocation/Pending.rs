//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::Invocation::Pending: pending fake invoker with drop flag and start signal
//!
//! ## Contract
//!
//! - `Fn(Dropped, Started)` builds an `Invoker` whose future arms a
//!   `DropFlag::Struct` for `Dropped`, adds one permit to `Started` and then
//!   awaits `std::future::pending`, so it never settles.
//!
//! ## Limits
//!
//! - Used to observe cancellation/timeout and cooperative drop; it never
//!   produces a value.

/// Pending invoker that signals `Started`, flags its drop and never
/// settles.
pub fn Fn(
	Dropped: Arc<AtomicBool>,

	Started: Arc<Semaphore>,
) -> Invoker {
	Arc::new(move |_invocation:Invocation| -> InvokerFuture {
		let Dropped = Dropped.clone();

		let Started = Started.clone();

		Box::pin(async move {
			let _Guard = DropFlag::Struct(Dropped);

			Started.add_permits(1);

			std::future::pending::<Result<Value, ProviderError>>().await
		})
	})
}

use std::sync::{
	Arc,
	atomic::AtomicBool,
};

use serde_json::Value;
use tokio::sync::Semaphore;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Invocation::{
		Invocation,
		Invoker,
		InvokerFuture,
	},
	Outcome::ProviderError,
};
use crate::IPC::ReactorConformance::Providers::Support::DropFlag;
