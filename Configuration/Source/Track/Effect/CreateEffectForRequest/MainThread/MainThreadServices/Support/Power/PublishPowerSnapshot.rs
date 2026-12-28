//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PublishPowerSnapshot: power snapshot publisher

/// Probes the current power state and emits a notification for each changed
/// field. The first call only seeds the snapshot (no event for the initial
/// state, matching `Event` semantics). The snapshot lives in
/// `ApplicationState.Feature.MainThread.Services.PowerState`.
pub(crate) async fn Fn(
	State:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct,
) {

	let Current = PowerSnapshot {
		Battery:IsOnBatteryPower(),

		Locked:IsScreenLocked(),

		Thermal:CurrentThermalState().to_string(),
	};

	let Previous = State.PowerState.Get("current");

	let BatteryChanged = Previous
		.as_ref()
		.and_then(|Snapshot| Snapshot.get("battery"))
		.and_then(Value::as_bool)
		.map(|Battery| Battery != Current.Battery)
		.unwrap_or(false);

	let ThermalChanged = Previous
		.as_ref()
		.and_then(|Snapshot| Snapshot.get("thermal"))
		.and_then(Value::as_str)
		.map(|Thermal| Thermal != Current.Thermal)
		.unwrap_or(false);

	let LockChanged = Previous
		.as_ref()
		.and_then(|Snapshot| Snapshot.get("locked"))
		.and_then(Value::as_bool)
		.map(|Locked| Locked != Current.Locked)
		.unwrap_or(false);

	crate::MainThreadWrite!(
		State.PowerState,

		Insert(
			"current".to_string(),

			json!({
				"battery": Current.Battery,
				"locked": Current.Locked,
				"observedAt": NowMillis(),
				"thermal": Current.Thermal,
			}),
		)
	);

	if BatteryChanged {
		#[cfg(feature = "ReactorBestEffort")]
		{
			crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
				"cocoon-main",

				&("ExtHostPower$onDidChangeOnBatteryPower".to_string()),

				json!([Current.Battery]),
			);
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			match crate::Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),

				"ExtHostPower$onDidChangeOnBatteryPower".to_string(),

				json!([Current.Battery]),
			)
			.await
			{
				Ok(()) => {},

				Err(Error) => {
					crate::dev_log!(
						"ipc",

						"warn: [SkyEmit] Cocoon notification failed: {:?}",

						Error
					);
				},
			}
		}
	}

	if ThermalChanged {
		#[cfg(feature = "ReactorBestEffort")]
		{
			crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
				"cocoon-main",

				&("ExtHostPower$onDidChangeThermalState".to_string()),

				json!([Current.Thermal]),
			);
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			match crate::Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),

				"ExtHostPower$onDidChangeThermalState".to_string(),

				json!([Current.Thermal]),
			)
			.await
			{
				Ok(()) => {},

				Err(Error) => {
					crate::dev_log!(
						"ipc",

						"warn: [SkyEmit] Cocoon notification failed: {:?}",

						Error
					);
				},
			}
		}
	}

	if LockChanged {
		if Current.Locked {
			#[cfg(feature = "ReactorBestEffort")]
			{
				crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
					"cocoon-main",

					&("ExtHostPower$onDidLockScreen".to_string()),

					json!([]),
				);
			}

			#[cfg(not(feature = "ReactorBestEffort"))]
			{
				match crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostPower$onDidLockScreen".to_string(),

					json!([]),
				)
				.await
				{
					Ok(()) => {},

					Err(Error) => {
						crate::dev_log!(
							"ipc",

							"warn: [SkyEmit] Cocoon notification failed: {:?}",

							Error
						);
					},
				}
			}
		} else {
			#[cfg(feature = "ReactorBestEffort")]
			{
				crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
					"cocoon-main",

					&("ExtHostPower$onDidUnlockScreen".to_string()),

					json!([]),
				);
			}

			#[cfg(not(feature = "ReactorBestEffort"))]
			{
				match crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostPower$onDidUnlockScreen".to_string(),

					json!([]),
				)
				.await
				{
					Ok(()) => {},

					Err(Error) => {
						crate::dev_log!(
							"ipc",

							"warn: [SkyEmit] Cocoon notification failed: {:?}",

							Error
						);
					},
				}
			}
		}
	}
}

use serde_json::{Value, json};

use crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::NowMillis::Fn as NowMillis;

use super::PowerSnapshot::Struct as PowerSnapshot;

use super::Probes::CurrentThermalState::Fn as CurrentThermalState;

use super::Probes::IsOnBatteryPower::Fn as IsOnBatteryPower;

use super::Probes::IsScreenLocked::Fn as IsScreenLocked;
