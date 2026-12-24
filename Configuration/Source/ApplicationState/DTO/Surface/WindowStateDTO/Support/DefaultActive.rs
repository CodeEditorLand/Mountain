//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultActive: DefaultActive

/// Default active flag used when `IsActive` is absent from serialized input.
pub(crate) fn Fn() -> bool { true }

use serde::Deserialize;
use serde::Serialize;
