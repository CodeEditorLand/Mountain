//! # LibraryMountain::RPC::CocoonService::Window::ShowQuickPick: quick pick prompt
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
//! - `Fn(Service, Request) -> Result<Response<ShowQuickPickResponse>, Status>`:
//!   maps `Request.items` to `QuickPickItem::Struct` values, calls
//!   `Service.Environment.ShowQuickPick` with `CanPickMany` and optional title
//!   and placeholder, and maps each selected label back to its index in
//!   `Request.items` by linear search.
//! - `MUST` resolve a selected label to the first request item with that label
//!   and drop a label that matches no item (mechanism: `position` inside
//!   `filter_map`).
//! - Refuses a provider failure as an empty response: `Ok(None)` and `Err` both
//!   return `ShowQuickPickResponse::default()`, and `Err` logs a warning
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not distinguish cancellation from failure: both return the default
//!   response.
//! - Does not preserve duplicate labels: a repeated label resolves to its first
//!   index.
//! - Does not forward `AlwaysShow` or `Detail`: both are always `None`.
use tonic::{Response, Status};
use Common::UserInterface::{
	DTO::{QuickPick, QuickPickItem},
	Provider::Trait as _,
};
use Vine::Generated::{ShowQuickPickRequest, ShowQuickPickResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Prompts for a quick pick and returns the selected item indices.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowQuickPickRequest,
) -> Result<Response<ShowQuickPickResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] show_quick_pick: {} items",
		Request.items.len()
	);

	let Items:Vec<QuickPickItem::Struct> = Request
		.items
		.iter()
		.map(|Item| {
			QuickPickItem::Struct {
				AlwaysShow:None,
				Description:match Item.description.is_empty() {
					true => None,
					false => Some(Item.description.clone()),
				},
				Detail:None,
				Label:Item.label.clone(),
				Picked:Some(Item.picked),
			}
		})
		.collect();

	match Service
		.Environment
		.ShowQuickPick(
			Items,
			Some(QuickPick::Struct {
				CanPickMany:Some(Request.can_pick_many),
				IgnoreFocusOut:None,
				PlaceHolder:match Request.placeholder.is_empty() {
					true => None,
					false => Some(Request.placeholder.clone()),
				},
				Title:match Request.title.is_empty() {
					true => None,
					false => Some(Request.title.clone()),
				},
			}),
		)
		.await
	{
		Ok(Some(Selected)) => {
			Ok(Response::new(ShowQuickPickResponse {
				selected_indices:{
					let Eliminated:Vec<u32> = Selected
						.iter()
						.filter_map(|Label| {
							Request
								.items
								.iter()
								.position(|Item| &Item.label == Label)
								.map(|Index| Index as u32)
						})
						.collect();

					Eliminated
				},
			}))
		},

		Ok(None) => Ok(Response::new(ShowQuickPickResponse::default())),

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] show_quick_pick failed: {}",
				Error
			);

			Ok(Response::new(ShowQuickPickResponse::default()))
		},
	}
}
