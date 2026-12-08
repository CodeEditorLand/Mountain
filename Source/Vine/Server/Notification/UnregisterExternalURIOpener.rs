use serde_json::Value;

use crate::Vine::Server::MountainVinegRPCService::MountainVinegRPCService;

/// Unregisters an external URI opener via Vine IPC.
pub async fn UnregisterExternalURIOpener(
	Service:&MountainVinegRPCService,

	Parameter:&Value,
) {
	// Remove any scheme entries registered under this opener_id from
	// the FeatureState map so `nativeHost:openExternal` stops routing
	// to a provider whose extension has deactivated.
	match Parameter.get("opener_id").and_then(Value::as_str) {
		Some(OpenerID) => {
			let mut Guard = Service
				.RunTime()
				.Environment
				.ApplicationState
				.Feature
				.ExternalURIOpeners
				.lock();

			Guard.retain(|_, Registration| Registration.OpenerID != OpenerID);
		},

		None => {},
	}

	// Also unregister from the Vine provider registry by handle (the
	// standard path for all provider-unregistration notifications).
	::Vine::Server::Notification::UnregisterExternalURIOpener::UnregisterExternalURIOpener(Service, Parameter).await;
}
