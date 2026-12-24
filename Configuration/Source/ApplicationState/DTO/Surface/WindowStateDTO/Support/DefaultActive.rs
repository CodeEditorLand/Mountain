//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultActive: DefaultActive

use serde::Deserialize;
use serde::Serialize;

/// Default active flag used when `IsActive` is absent from serialized input.
pub(in super::super) fn Fn() -> bool { true }
