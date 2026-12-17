//! # Mountain::RPC::CocoonService::Window::ShowQuickPick
//!
//! ## What this is
//!
//! Displays a quick-pick UI through the `UserInterfaceProvider`, mapping the
//! returned labels back to indices by linear search so the response carries
//! stable `selected_indices`.
//!
//! ## What it refuses
//!
//! - Provider failures: logged as warnings and an empty response returned.
use tonic::{Response, Status};
use CommonLibrary::UserInterface::{
	DTO::{QuickPick, QuickPickItem},
	Provider::Trait as _,
};
use ::Vine::Generated::{ShowQuickPickRequest, ShowQuickPickResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
				Label:Item.label.clone(),
				Description:match Item.description.is_empty() {
					true => None,
					false => Some(Item.description.clone()),
				},
				Detail:None,
				Picked:Some(Item.picked),
				AlwaysShow:None,
			}
		})
		.collect();

	let Options = Some(QuickPick::Struct {
		Title:match Request.title.is_empty() {
			true => None,
			false => Some(Request.title.clone()),
		},
		PlaceHolder:match Request.placeholder.is_empty() {
			true => None,
			false => Some(Request.placeholder.clone()),
		},
		CanPickMany:Some(Request.can_pick_many),
		IgnoreFocusOut:None,
	});

	match Service.environment.ShowQuickPick(Items, Options).await {
		Ok(Some(Selected)) => {
			let SelectedIndices:Vec<u32> = Selected
				.iter()
				.filter_map(|Label| {
					Request
						.items
						.iter()
						.position(|Item| &Item.label == Label)
						.map(|Index| Index as u32)
				})
				.collect();

			Ok(Response::new(ShowQuickPickResponse {
				selected_indices:SelectedIndices,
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
