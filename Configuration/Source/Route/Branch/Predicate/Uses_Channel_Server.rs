//! # LibraryMountain::Route::Branch::Predicate::Uses_Channel_Server: channel-server predicate

use crate::Route::Dimension::{Transport, Workbench};
use crate::Route::Record::Struct;

/// Whether the route serves the vanilla `IMainProcessService`/`ChannelClient`
/// over Tauri IPC (`Transport` is `TauriChannel` or `TauriIPC` and the
/// workbench is not the legacy `Sky` bridge, which keeps
/// `TauriMainProcessService`). The Vine gRPC transports (`VineGRPC` and
/// `VineGRPCWeb`) do not use the R5 channel server.
pub fn Fn(Route:&Struct) -> bool {
	matches!(
		Route.Transport,
		Transport::Enum::Enum::TauriChannel | Transport::Enum::Enum::TauriIPC
	) && Route.Workbench != Workbench::Enum::Enum::Sky
}
