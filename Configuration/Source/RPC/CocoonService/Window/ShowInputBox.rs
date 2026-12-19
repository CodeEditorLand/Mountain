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
use Common::UserInterface::{DTO::InputBox, Provider::Trait as _};
use Vine::Generated::{ShowInputBoxRequest, ShowInputBoxResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowInputBoxRequest,
) -> Result<Response<ShowInputBoxResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] show_input_box");

	let Options = Some(InputBox::Struct {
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
	});

	match Service.Environment.ShowInputBox(Options).await {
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
