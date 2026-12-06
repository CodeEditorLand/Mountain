use serde_json::Value;

use crate::Vine::Server::MountainVinegRPCService::MountainVinegRPCService;

/// Unregisters a URI handler via Vine IPC.
pub async fn UnregisterURIHandler(
	Service:&MountainVinegRPCService,

	Parameter:&Value,
) {
	::Vine::Server::Notification::UnregisterURIHandler::UnregisterURIHandler(
		Service, Parameter,
	)
	.await;
}
