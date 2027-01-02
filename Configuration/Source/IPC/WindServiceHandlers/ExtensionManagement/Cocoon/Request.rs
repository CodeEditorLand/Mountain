//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::Request: two-way RPC bridge
//!
//! ## Contract
//!
//! - `Fn(Arguments:Vec<Value>) -> Result<Value, String>`: reads the method
//!   string from slot 0 and the payload from slot 1 (defaulting to `Null`),
//!   waits up to 5 s for `cocoon-main` to connect, then sends a request with a
//!   30 s reply timeout.
//! - MUST bind the admitted IPC request's cooperative cancellation scope to the
//!   in-flight gRPC call: when the call arrived through a correlated invoke
//!   (`IPC::Cancellation::Scoped`), a Sky/Wind `Cancel` envelope cancels the
//!   shared `Hosted::Time::Scope::Scope` handle, a watcher task awaits that
//!   cancellation and mirrors it into a `watch` signal, and
//!   `Vine::Client::Dispatch::SendRequest::Cancellable::Fn` races the call
//!   against that signal and sends `CancelOperation` for the request id instead
//!   of waiting for the 30 s reply timeout. An uncorrelated call keeps the
//!   plain `SendRequest::Fn` path.
//! - Refuses a missing or non-string method in slot 0 with `"cocoon:request
//!   requires method string in slot 0"` (mechanism: `match` on `Option`).
//! - Refuses a failed or cancelled request with `"cocoon:request <method>
//!   failed: <error>"` using the debug-formatted error (mechanism: `Result` /
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not fail when the 5 s connection wait times out; it proceeds to send
//!   anyway (the wait result is discarded).
//! - Does not interpret the reply payload.
//! - The cancel token is read from the
//!   `IPC::Cancellation::State::CurrentRequest` task-local at handler entry.
//!   Outside a correlated invoke (direct router tests, gRPC paths) there is no
//!   token and the call is not cancellable.
//! - The IPC handle is the shared `Hosted::Time::Scope::Scope`, not a private
//!   `AtomicBool`: the watcher awaits `Cancellation::Cancelled()` (no poll
//!   interval) and exits when the call settles and drops the watch receiver.

use serde_json::Value;
use tokio::sync::watch;
use Hosted::Time::Scope::Scope as Cancellation;

use crate::IPC::Cancellation::State::CurrentRequest;

/// Reads the admitted request's cooperative cancel token from the task-local.
///
/// Returns `None` outside a correlated invoke or when the in-flight entry has
/// already been removed.
fn CurrentCancelToken() -> Option<Cancellation> {
	CurrentRequest::Const
		.try_with(|(ID, Registry)| {
			Registry.read(ID.as_str(), |_, Entry| Entry.Cancelled.clone())
		})
		.ok()
		.flatten()
}

/// Builds a `watch` cancel signal mirroring the shared cancellation scope.
///
/// An already-cancelled scope yields a receiver that observes `true`
/// immediately; otherwise a watcher task awaits the scope's cancellation and
/// copies it into the channel, exiting when the call settles and drops the
/// receiver (so the watcher never keeps the scope alive after settlement).
fn CancelSignal(Token: Cancellation) -> watch::Receiver<bool> {
	let Cancelled = Token.Is_Cancelled();

	let (Sender, Receiver) = watch::channel(Cancelled);

	if Cancelled {
		return Receiver;
	}

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			tokio::select! {
				biased;

				() = Token.Cancelled() => {
					let _ = Sender.send(true);
				},

				() = Sender.closed() => {},
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Receiver
}

/// Sends the method in slot 0 to `cocoon-main` with slot 1 as payload and
/// returns the reply.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or is not a string, or when the
/// request fails, is cancelled or times out.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	dev_log!("ipc", "cocoon:request method={:?}", Arguments.first());

	match Arguments.first().and_then(|V| V.as_str()).map(|S| S.to_string()) {
		None => {
			Err("cocoon:request requires method string in slot 0".to_string())
		},

		Some(Method) => {
			let CancelToken = CurrentCancelToken();

			// Boot-race guard: the renderer can dispatch `cocoon:request`
			// before Cocoon's gRPC handshake completes. 5000 ms
			// chosen because the bundled-electron boot trace shows
			// Cocoon's `Successfully connected` lands ~620 log
			// lines after the workbench's first request.
			let _ = Vine::Client::Connection::WaitForClientConnection::Fn(
				"cocoon-main",
				5000,
			)
			.await;

			let Payload =
				Arguments.get(1).cloned().unwrap_or(::serde_json::Value::Null);

			(match CancelToken {
				Some(Token) => {
					Vine::Client::Dispatch::SendRequest::Cancellable::Fn(
						"cocoon-main",
						Method.clone(),
						Payload,
						30_000,
						CancelSignal(Token),
					)
					.await
				},

				None => {
					Vine::Client::Dispatch::SendRequest::Fn(
						"cocoon-main",
						Method.clone(),
						Payload,
						30_000,
					)
					.await
				},
			})
			.map_err(|Error| {
				format!("cocoon:request {} failed: {:?}", Method, Error)
			})
		},
	}
}

#[cfg(test)]
mod Test {
	use std::{sync::Arc, time::Duration};

	/// A token that is already flipped yields a cancelled watch signal.
	#[test]
	fn AlreadyCancelledTokenYieldsCancelledSignal() {
		let Token = Cancellation::New();

		assert!(Token.Cancel());

		assert!(*CancelSignal(Token).borrow());
	}

	/// Flipping the atomic token after the signal is built reaches the watch
	/// receiver.
	#[tokio::test]
	async fn FlippedTokenReachesWatchSignal() {
		let Token = Cancellation::New();

		let mut Signal = CancelSignal(Token.clone());

		assert!(!*Signal.borrow());

		assert!(Token.Cancel());

		let Changed =
			tokio::time::timeout(Duration::from_secs(1), Signal.changed())
				.await;

		assert!(Changed.is_ok());

		assert!(Changed.unwrap().is_ok());

		assert!(*Signal.borrow());
	}

	/// Outside a correlated invoke there is no task-local and therefore no
	/// cancel token.
	#[test]
	fn CurrentCancelTokenIsAbsentOutsideCorrelatedInvoke() {
		assert!(CurrentCancelToken().is_none());
	}

	/// Inside a correlated invoke the token is read from the in-flight entry
	/// the `Cancel` envelope flips.
	#[tokio::test]
	async fn CurrentCancelTokenReadsRegistryEntry() {
		let Token = Cancellation::New();

		let Registry:crate::IPC::Cancellation::State::Registry::StateRegistryType =
			Arc::new(bbtree::BBTreeMap::new());

		let _ = Registry.insert(
			"wind-1".to_string(),
			crate::IPC::Cancellation::State::InFlight::StateInFlight {
				AdmittedAt: Hosted::Time::Now_Millis::Fn(),

				Bound: Arc::new(std::sync::Mutex::new(
					crate::IPC::Cancellation::State::Target::Enum::Unbound,
				)),

				Cancelled: Token.clone(),

				Channel: "wind".to_string(),

				Command: "cocoon:request".to_string(),

				Sequence: 0,
			},
		);

		let Read = CurrentRequest::Const
			.scope(("wind-1".to_string(), Registry), async {
				CurrentCancelToken()
			})
			.await
			.expect("correlated invoke must expose its cancel token");

		assert!(!Read.Is_Cancelled());

		assert!(Token.Cancel());

		assert!(Read.Is_Cancelled());
	}

	use super::*;
}
