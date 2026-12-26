//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Message::ShowWarningMessage: show a warning message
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
//! - `Fn(Service, Request) -> Result<Response<ShowMessageResponse>, Status>`:
//!   forwards `Request.message` and the optional `Request.items` to
//!   `Service.Environment.ShowMessage` with `Severity::Enum::Warning` and
//!   returns `success: true`.
//! - `MUST NOT` fail on a provider error: the `ShowMessage` result is discarded
//!   with `let _ =` (mechanism: ignored `Result`).
//!
//! ## Limits
//!
//! - Does not guarantee the message was shown: provider errors are ignored and
//!   `success: true` is returned unconditionally.
//! - Does not report the user's choice: items are forwarded but no selected
//!   index is returned.
//! - `ShowMessageRequest` carries only `Message` and `Items`, so the ext-host
//!   `detail`/`modal`/`title` options cannot be forwarded on this typed gRPC
//!   path (the generic `showMessage` request path forwards them).

/// Shows a warning-severity message with optional items and reports
/// `success: true`.
pub async fn Fn(
	Service:&Struct,

	Request:ShowMessageRequest,
) -> Result<Response<ShowMessageResponse>, Status> {

	dev_log!(
		"cocoon",

		"warn: [CocoonService] show_warning_message: {}",

		Request.message
	);

	let Item:Option<serde_json::Value> = match Request.items.is_empty() {
		true => None,

		false => Some(serde_json::json!(Request.items)),
	};

	let _ = Service
		.Environment
		.ShowMessage(Severity::Enum::Warning, Request.message, Item)
		.await;

	Ok(Response::new(ShowMessageResponse { success:true }))
}

use tonic::{Response, Status};

use Common::UserInterface::{DTO::Severity, Provider::Trait as _};

use Vine::Generated::{ShowMessageRequest, ShowMessageResponse};

use crate::{RPC::CocoonService::Struct, dev_log};
