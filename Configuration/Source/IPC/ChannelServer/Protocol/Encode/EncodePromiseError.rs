//! # LibraryMountain::IPC::ChannelServer::Protocol::Encode::EncodePromiseError: `ResponseType::PromiseError` frame `[202, ID]` + `{name, message, stack}`

/// `ResponseType::PromiseError` frame `[202, ID]` + `{name, message, stack}`.
pub fn Fn(ID: i64, Name: &str, Message: &str) -> Vec<u8> {
	let Data = serde_json::json!({
		"message": Message,
		"name": Name,
	});

	VQL::Codec::WriteFrame::Fn(
		&VQL::Convert::Header::Fn(vec![
			VQL::Convert::Int::Fn(ResponseType::PromiseError::Const),
			VQL::Convert::Int::Fn(ID),
		]),
		&VQL::Convert::FromJSON::Fn(&Data),
	)
}

use crate::IPC::ChannelServer::{
	Protocol::Shape::ResponseType,
	VQL,
	VQL::Model::Value::ModelValueEnum as Value,
};
