//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Message::ShowInformationMessage: show an info message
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
//!   delegates `message`/`items` extraction to the
//!   `VSCodeAPI/window/showInformationMessage` tile
//!   (`VSCodeAPI::window::showInformationMessage::Effect::Resolve::Fn(&
//!   params_json)`), forwards the message and optional items to
//!   `Service.Environment.ShowMessage` with `Severity::Enum::Info` and returns
//!   `success: true`.
//! - Decodes the tile instruction through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds; a malformed, empty or boundary-rejected
//!   instruction becomes `null` (explicit typed default policy), preserving the
//!   previous `unwrap_or(Value::Null)` fallback.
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

/// Shows an info-severity message with optional items and reports
/// `success: true`.
pub async fn Fn(
	Service:&Struct,

	Request:ShowMessageRequest,
) -> Result<Response<ShowMessageResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] show_information_message: {}",

		Request.message
	);

	// The `VSCodeAPI/window/showInformationMessage` tile owns message/items
	// extraction; this handler keeps the gRPC response shape.
	let Params_JSON = serde_json::json!({
		"items":Request.items,
		"message":Request.message,
	})
	.to_string();

	let Instruction = crate::Tile::Layer::Dispatch::Fn(
		crate::VSCodeAPI::window::showInformationMessage::Contract::SURFACE::Const,

		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Limit = Hosted::Boundary::Limit::Default::Fn();

	let Parsed:serde_json::Value =
		Hosted::Boundary::Decode::Fn(&Instruction, &Limit)
			.unwrap_or(serde_json::Value::Null);

	let Message = Parsed
		.get("message")
		.and_then(serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let Item:Option<serde_json::Value> = Parsed
		.get("items")
		.cloned()
		.filter(|Value| Value.as_array().is_some_and(|Item| !Item.is_empty()));

	let _ = Service
		.Environment
		.ShowMessage(Severity::Enum::Info, Message, Item)
		.await;

	Ok(Response::new(ShowMessageResponse { success:true }))
}

use tonic::{Response, Status};

use Common::UserInterface::{DTO::Severity, Provider::Trait as _};

use Vine::Generated::{ShowMessageRequest, ShowMessageResponse};

use crate::{RPC::CocoonService::Struct, dev_log};
