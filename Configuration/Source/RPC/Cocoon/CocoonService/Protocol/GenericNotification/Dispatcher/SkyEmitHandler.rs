//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Dispatcher::SkyEmitHandler: emit handler signature

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Signature of a fire-and-forget Sky-emit handler.
pub(super) type Type = fn(Value, &MountainEnvironment);
