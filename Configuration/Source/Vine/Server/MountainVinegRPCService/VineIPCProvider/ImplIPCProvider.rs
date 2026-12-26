//! # LibraryMountain::Vine::Server::MountainVinegRPCService::VineIPCProvider::ImplIPCProvider: IPC provider trait
//!
//! ## Contract
//!
//! - Implements `Vine::Host::IPCProvider::Trait`: `SendRequest` forwards
//!   through `Vine::Client::Dispatch::SendRequest::Fn`; `SendNotification`
//!   spawns `Vine::Client::Dispatch::SendNotification::Fn` with
//!   `ReactorBestEffort` off and submits to the bounded notification proactor
//!   (`ReactorBestEffort::Submit::Fn`) with the feature on.
//! - With `ReactorBestEffort` on a non-accepted submission outcome is logged
//!   with its detail and kind instead of being discarded with `let _ =`.
//!
//! ## Limits
//!
//! - `SendRequest` maps errors to `Vine::Error::VineError::Enum::RPCError`.
//! - With `ReactorBestEffort` off the spawned direct send is preserved and a
//!   failed send is logged with its error instead of being silently discarded.

impl Vine::Host::IPCProvider::Trait for Struct {
	fn SendRequest(
		&self,

		Channel:&str,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<
		'_,
		Vine::Error::Result::Type<serde_json::Value>,
	> {
		let Channel = Channel.to_string();

		Box::pin(async move {
			crate::Vine::Client::Dispatch::SendRequest::Fn(
				&Channel,
				Channel.clone(),
				Payload,
				10_000,
			)
			.await
			.map_err(|E| {
				Vine::Error::VineError::Enum::RPCError(format!("{:?}", E))
			})
		})
	}

	fn SendNotification(
		&self,

		Channel:&str,

		Method:&str,

		Payload:serde_json::Value,
	) {
		#[cfg(feature = "ReactorBestEffort")]
		{
			let Submitted =
				crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
					Channel.to_string(),

					Method.to_string(),

					Payload,
				);

			if let Some(Detail) = DegradedDetail(&Submitted) {
				crate::dev_log!(
					"ipc",
					"warn: [VineIPCProvider] notification '{}' to sidecar \
					 '{}' degraded: {}",
					Method,
					Channel,
					Detail
				);
			}
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			let Channel = Channel.to_string();

			let Method = Method.to_string();

			tauri::async_runtime::spawn(async move {
				if let Err(Error) =
					crate::Vine::Client::Dispatch::SendNotification::Fn(
						Channel, Method, Payload,
					)
					.await
				{
					crate::dev_log!(
						"ipc",
						"warn: [VineIPCProvider] direct notification \
						 failed: {:?}",
						Error
					);
				}
			});
		}
	}
}

#[cfg(feature = "ReactorBestEffort")]
use ::Reactor::BestEffort::Outcome;

/// Describe a non-accepted best-effort notification outcome, or `None` when
/// the proactor accepted it (`Queued`/`Delivered`).
#[cfg(feature = "ReactorBestEffort")]
fn DegradedDetail(Submitted:&Outcome<()>) -> Option<String> {
	match Submitted {
		Outcome::Queued { .. } | Outcome::Delivered { .. } => None,

		Other => {
			Some(format!(
				"{} (kind={})",
				Other.detail().unwrap_or("notification not accepted"),
				Other.kind()
			))
		},
	}
}

use super::Struct;

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Reactor::BestEffort::Outcome;

	use super::{DegradedDetail, Struct};

	#[test]
	fn queued_notification_is_accepted_and_degraded_outcome_is_described() {
		assert!(DegradedDetail(&Outcome::queued(())).is_none());

		assert!(DegradedDetail(&Outcome::delivered(())).is_none());

		let Detail = DegradedDetail(&Outcome::degraded(
			(),
			"no Tokio runtime; notification not scheduled",
		))
		.expect("degraded outcome must be reported");

		assert!(Detail.contains("no Tokio runtime"));

		assert!(Detail.contains("kind=degraded"));
	}

	#[test]
	fn send_notification_outside_runtime_degrades_without_panicking() {
		let Before =
			crate::Environment::Transport::IPCProvider::ReactorBestEffort::Diagnostics::Snapshot();

		Vine::Host::IPCProvider::Trait::SendNotification(
			&Struct,
			format!("cocoon-{}", "test").as_str(),
			"test:notify",
			serde_json::json!({ "probe": true }),
		);

		let After =
			crate::Environment::Transport::IPCProvider::ReactorBestEffort::Diagnostics::Snapshot();

		assert!(After.degraded >= Before.degraded + 1);
	}
}
