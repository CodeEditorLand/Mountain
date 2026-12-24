//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultFocused: DefaultFocused

use serde::Deserialize;
use serde::Serialize;

/// Default focus flag used when `IsFocused` is absent from serialized input.
pub(in super::super) fn Fn() -> bool { true }
