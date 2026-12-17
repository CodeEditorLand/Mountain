//! # Mountain::RPC::CocoonService::Window::DisposeWebviewPanel
//!
//! ## What this is
//!
//! Disposes a webview panel: emits `sky://webview/dispose` with `{panelId}` so
//! the Sky listener at `SkyBridge.ts:2344` (destructuring `{panelID}`) lands
//! in the same DOM `cel:webview:dispose` CustomEvent as the sibling emitter.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{DisposeWebviewPanelRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:DisposeWebviewPanelRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] dispose_webview_panel: handle={}",
		Request.handle
	);

	let _ = Service
		.environment
		.ApplicationHandle
		.emit("sky://webview/dispose", json!({ "panelId": Request.handle }));

	Ok(Response::new(Empty {}))
}
