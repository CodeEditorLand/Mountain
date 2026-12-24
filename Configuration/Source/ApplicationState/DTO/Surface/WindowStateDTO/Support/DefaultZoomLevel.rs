//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultZoomLevel: DefaultZoomLevel

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultZoom::Const as DefaultZoom;

/// Default zoom level used when `ZoomLevel` is absent from serialized input.
pub(in super::super) fn Fn() -> f64 { DefaultZoom }
