//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultFocused: DefaultFocused

/// Default focus flag used when `IsFocused` is absent from serialized input.
pub(crate) fn Fn() -> bool { true }

use serde::Deserialize;
use serde::Serialize;
