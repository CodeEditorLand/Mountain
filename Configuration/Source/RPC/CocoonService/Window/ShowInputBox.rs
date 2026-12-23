//! # LibraryMountain::RPC::CocoonService::Window::ShowInputBox: input box prompt
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<ShowInputBoxResponse>, Status>`:
//!   builds an `InputBox::Struct` from the request's title, placeholder, value,
//!   prompt and password flag (empty strings and `password: false` become
//!   `None`) and returns the entered value with `cancelled: false`.
//! - `MUST` return `cancelled: true` with an empty `value` when the provider
//!   yields `Ok(None)` or `Err` (mechanism: `match`).
//! - Refuses a provider failure as cancellation: logs a warning and returns
//!   `cancelled: true` with an empty `value` (mechanism: `match` arm).
//!
//! ## Limits
//!
//! - Does not return provider errors to the caller: every failure is reported
//!   as a cancellation.
//! - Does not distinguish user cancellation from a provider failure.
//! - Does not pass `IgnoreFocusOut`: the `ShowInputBoxRequest` proto has no
//!   field for it, so it is always `None` (the generic Cocoon request path
//!   forwards it through `WindowDialogs::ShowInputBox`).
use tonic::{Response, Status};
use Common::UserInterface::{DTO::InputBox, Provider::Trait as _};
use Vine::Generated::{ShowInputBoxRequest, ShowInputBoxResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Prompts for a single input value through the UI provider.
///
/// Returns `cancelled: true` with an empty value when the provider returns
/// `Ok(None)` or fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowInputBoxRequest,
) -> Result<Response<ShowInputBoxResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] show_input_box");

	match Service
		.Environment
		.ShowInputBox(Some(InputBox::Struct {
			IgnoreFocusOut:None,
			IsPassword:match Request.password {
				true => Some(true),
				false => None,
			},
			PlaceHolder:match Request.placeholder.is_empty() {
				true => None,
				false => Some(Request.placeholder),
			},
			Prompt:match Request.prompt.is_empty() {
				true => None,
				false => Some(Request.prompt),
			},
			Title:match Request.title.is_empty() {
				true => None,
				false => Some(Request.title),
			},
			Value:match Request.value.is_empty() {
				true => None,
				false => Some(Request.value),
			},
		}))
		.await
	{
		Ok(Some(Value)) => {
			Ok(Response::new(ShowInputBoxResponse {
				cancelled:false,
				value:Value,
			}))
		},

		Ok(None) => {
			Ok(Response::new(ShowInputBoxResponse {
				cancelled:true,
				value:String::new(),
			}))
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] show_input_box failed: {}",
				Error
			);

			Ok(Response::new(ShowInputBoxResponse {
				cancelled:true,
				value:String::new(),
			}))
		},
	}
}
