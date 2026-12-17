//! # Mountain::RPC::CocoonService::Window::ShowInputBox
//!
//! ## What this is
//!
//! Displays an input-box UI from the request's title, placeholder, value,
//! prompt and password flag (empty fields become `None`); returns the entered
//! value or `cancelled: true` with an empty value.
//!
//! ## What it refuses
//!
//! - Provider failures: logged as warnings and returned as cancelled.
use tonic::{Response, Status};
use CommonLibrary::UserInterface::{DTO::InputBox, Provider::Trait as _};
use ::Vine::Generated::{ShowInputBoxRequest, ShowInputBoxResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowInputBoxRequest,
) -> Result<Response<ShowInputBoxResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] show_input_box");

	let Options = Some(InputBox::Struct {
		Title:match Request.title.is_empty() {
			true => None,
			false => Some(Request.title),
		},
		PlaceHolder:match Request.placeholder.is_empty() {
			true => None,
			false => Some(Request.placeholder),
		},
		Value:match Request.value.is_empty() {
			true => None,
			false => Some(Request.value),
		},
		Prompt:match Request.prompt.is_empty() {
			true => None,
			false => Some(Request.prompt),
		},
		IsPassword:match Request.password {
			true => Some(true),
			false => None,
		},
		IgnoreFocusOut:None,
	});

	match Service.environment.ShowInputBox(Options).await {
		Ok(Some(Value)) => {
			Ok(Response::new(ShowInputBoxResponse {
				value:Value,
				cancelled:false,
			}))
		},

		Ok(None) => {
			Ok(Response::new(ShowInputBoxResponse {
				value:String::new(),
				cancelled:true,
			}))
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] show_input_box failed: {}",
				Error
			);

			Ok(Response::new(ShowInputBoxResponse {
				value:String::new(),
				cancelled:true,
			}))
		},
	}
}
