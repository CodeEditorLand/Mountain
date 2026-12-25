//! # LibraryMountain::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultZoomLevel: DefaultZoomLevel

/// Default zoom level used when `ZoomLevel` is absent from serialized input.
pub(crate) fn Fn() -> f64 { DefaultZoom }

use serde::Deserialize;

use serde::Serialize;

use crate::ApplicationState::DTO::Surface::WindowStateDTO::Support::DefaultZoom::Const as DefaultZoom;
