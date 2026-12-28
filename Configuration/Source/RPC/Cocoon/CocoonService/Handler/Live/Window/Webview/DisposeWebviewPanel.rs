//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Webview::DisposeWebviewPanel: emits webview disposal
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: emits
//!   `sky://webview/dispose` with `{panelID: Request.handle}` and returns
//!   `Empty`.
//!
//! ## Limits
//!
//! - Does not call the `WebviewProvider` dispose trait; it only emits the
//!   event.
//! - Does not report emission failures: the result is discarded.
//! - Does not verify that the panel exists.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits `sky://webview/dispose` for `Request.handle` and returns `Empty`.
pub async fn Fn(
	Service:&Struct,

	Request:DisposeWebviewPanelRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] dispose_webview_panel: handle={}",

		Request.handle
	);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://webview/dispose",

		json!({ "panelID": Request.handle }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{DisposeWebviewPanelRequest, Empty};

use crate::{RPC::CocoonService::Struct, dev_log};
