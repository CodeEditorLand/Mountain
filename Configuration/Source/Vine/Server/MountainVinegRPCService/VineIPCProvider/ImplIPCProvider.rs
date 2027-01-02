//! # LibraryMountain::Vine::Server::MountainVinegRPCService::VineIPCProvider::ImplIPCProvider: IPC provider trait
//!
//! ## Contract
//!
//! - Implements the shared `Common::Workbench::IPC::Provider::IPCProviderTrait`
//!   (the only IPC provider trait; Vine owns no parallel seam):
//!   `SendRequestToSideCar` forwards through
//!   `Vine::Client::Dispatch::SendRequest::Fn` with the caller's method and
//!   timeout; `SendNotificationToSideCar` spawns
//!   `Vine::Client::Dispatch::SendNotification::Fn` with `ReactorBestEffort`
//!   off and submits to the bounded notification proactor
//!   (`ReactorBestEffort::Submit::Fn`) with the feature on.
//! - The `Common::Environment::RuntimeEnvironment` marker is implemented for
//!   the stateless provider struct, satisfying the trait's `Send + Sync +
//!   'static` environment bound.
//! - With `ReactorBestEffort` on a non-accepted submission outcome is logged
//!   with its detail and kind and returned as `Common::ErrorCommon::IPCError`
//!   instead of being discarded with `let _ =`.
//!
//! ## Limits
//!
//! - `SendRequestToSideCar` maps Vine errors to `Common::ErrorCommon::IPCError`
//!   through the shared `Requests::MapVineError::Fn`.
//! - With `ReactorBestEffort` off the spawned direct send is preserved and a
//!   failed send is logged with its error instead of being silently discarded.

impl Common::Environment::RuntimeEnvironment
	for MountainVinegRPCServiceVineIPCProvider
{
}

#[async_trait]
impl Common::Workbench::IPC::Provider::IPCProviderTrait
	for MountainVinegRPCServiceVineIPCProvider
{
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier: String,

		Method: String,

		Parameters: serde_json::Value,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		#[cfg(feature = "ReactorBestEffort")]
		{
			let Submitted =
				crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
					SideCarIdentifier.clone(),

					Method.clone(),

					Parameters,
				);

			match Hosted::Execution::Recovery::Outcome::Describe(&Submitted) {
				Some(Detail) => {
					crate::dev_log!(
						"ipc",
						"warn: [VineIPCProvider] notification '{}' to sidecar \
						 '{}' degraded: {}",
						Method,
						SideCarIdentifier,
						Detail
					);

					Err(Common::Error::Common::ErrorCommon::IPCError {
						Description: Detail,
					})
				},

				None => Ok(()),
			}
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			Hosted::Execution::Spawn::Tauri(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					M!(Vine::Client::Dispatch::SendNotification::Fn(
						SideCarIdentifier, Method, Parameters,
					)
					.await |> Best_Effort(|Error| crate::dev_log!(
						"ipc",

						"warn: [VineIPCProvider] direct notification \
						 failed: {:?}",
						Error
					)));
				},
			);

			Ok(())
		}
	}

	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier: String,

		Method: String,

		Parameters: serde_json::Value,

		TimeoutMilliseconds: u64,
	) -> Result<serde_json::Value, Common::Error::Common::ErrorCommon> {
		Vine::Client::Dispatch::SendRequest::Fn(
			&SideCarIdentifier,
			Method,
			Parameters,
			TimeoutMilliseconds,
		)
		.await
		.map_err(|Error| {
			crate::Environment::Transport::IPCProvider::Requests::MapVineError::Fn(Error)
		})
	}
}

use async_trait::async_trait;

use super::MountainVinegRPCServiceVineIPCProvider;

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Hosted::Execution::BestEffort::Outcome::Outcome;
	use Hosted::Execution::Recovery::Outcome::Describe;

	use super::MountainVinegRPCServiceVineIPCProvider;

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

		let Submitted = futures::executor::block_on(
			<MountainVinegRPCServiceVineIPCProvider as Common::Workbench::IPC::Provider::IPCProviderTrait>::SendNotificationToSideCar(
				&MountainVinegRPCServiceVineIPCProvider,

				format!("cocoon-{}", "test"),

				"test:notify".to_string(),

				serde_json::json!({ "probe": true }),
			),
		);

		assert!(
			Submitted.is_err(),
			"degraded submission must surface its detail"
		);

		assert!(crate::Environment::Transport::IPCProvider::ReactorBestEffort::Diagnostics::Snapshot().degraded >= Before.degraded + 1);
	}
}
