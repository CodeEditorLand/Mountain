//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Dispatcher::SkyEmitHandler: emit handler signature

/// Signature of a fire-and-forget Sky-emit handler.
pub(super) type DispatcherSkyEmitHandler = fn(Value, &MountainEnvironment);

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
