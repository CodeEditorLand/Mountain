//! # LibraryMountain::Route::Branch::Predicate::Uses_Channel_Server: channel-server predicate

/// Whether the route serves the vanilla `IMainProcessService`/`ChannelClient`
/// over Tauri IPC (`Transport` is `TauriChannel` or `TauriIPC` and the
/// workbench is not the legacy `Sky` bridge, which keeps
/// `TauriMainProcessService`). The Vine gRPC transports (`VinegRPC` and
/// `VinegRPCWeb`) do not use the R5 channel server.
pub fn Fn(Route: &RouteRecordRow) -> bool {
	matches!(
		Route.Transport,
		Transport::Enum::DimensionTransportEnum::TauriChannel
			| Transport::Enum::DimensionTransportEnum::TauriIPC
	) && Route.Workbench != Workbench::Enum::DimensionWorkbench::Sky
}

use crate::Route::{
	Dimension::{Transport, Workbench},
	Record::RouteRecordRow,
};
