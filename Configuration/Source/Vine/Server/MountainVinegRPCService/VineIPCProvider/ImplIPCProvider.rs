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

impl Vine::Host::IPCProvider::HostIPCProvider for MountainVinegRPCServiceVineIPCProvider {
	fn SendRequest(
		&self,

		Channel:&str,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<
		'_,
		Vine::Error::Result::ErrorResultType<serde_json::Value>,
	> {
		let Channel = Channel.to_string();

		Box::pin(async move {
			Vine::Client::Dispatch::SendRequest::Fn(
				&Channel,
				Channel.clone(),
				Payload,
				10_000,
			)
			.await
			.map_err(|E| {
				Vine::Error::VineError::ErrorVineError::RPCError(format!("{:?}", E))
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
			if let Some(Detail) = Hosted::Execution::Recovery::Outcome::Describe(&crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
					Channel.to_string(),

					Method.to_string(),

					Payload,
				)) {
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

			Hosted::Execution::Spawn::Tauri(Hosted::Execution::Lane::ExecutionLane::Background, async move {
				M!(Vine::Client::Dispatch::SendNotification::Fn(
					Channel, Method, Payload,
				)
				.await |> Best_Effort(|Error| crate::dev_log!(
					"ipc",

					"warn: [VineIPCProvider] direct notification \
					 failed: {:?}",
					Error
				)));
			});
		}
	}
}

use super::MountainVinegRPCServiceVineIPCProvider;

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Hosted::Execution::BestEffort::Outcome;
	use Hosted::Execution::Recovery::Outcome::Describe;

	use super::Struct;

	#[test]
	fn queued_notification_is_accepted_and_degraded_outcome_is_described() {
		assert!(Describe(&Outcome::queued(())).is_none());

		assert!(Describe(&Outcome::delivered(())).is_none());

		let Detail = Describe(&Outcome::degraded(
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

		Vine::Host::IPCProvider::HostIPCProvider::SendNotification(
			&Struct,
			format!("cocoon-{}", "test").as_str(),
			"test:notify",
			serde_json::json!({ "probe": true }),
		);

		assert!(crate::Environment::Transport::IPCProvider::ReactorBestEffort::Diagnostics::Snapshot().degraded >= Before.degraded + 1);
	}
}
