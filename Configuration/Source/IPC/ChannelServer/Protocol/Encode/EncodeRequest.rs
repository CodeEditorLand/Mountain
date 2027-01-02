//! # LibraryMountain::IPC::ChannelServer::Protocol::Encode::EncodeRequest: client-bound request frame `[Type, ID, Channel, Name]` + JSON body

/// Client-bound request frame `[Type, ID, Channel, Name]` + JSON body.
pub fn Fn(
	Type: i64,

	ID: i64,

	Channel: &str,

	Name: &str,

	Arg: &serde_json::Value,
) -> Vec<u8> {
	VQL::Codec::WriteFrame::Fn(
		&VQL::Convert::Header::Fn(vec![
			VQL::Convert::Int::Fn(Type),
			VQL::Convert::Int::Fn(ID),
			VQL::Convert::Text::Fn(Channel),
			VQL::Convert::Text::Fn(Name),
		]),
		&VQL::Convert::FromJSON::Fn(Arg),
	)
}

use crate::IPC::ChannelServer::{
	Protocol::Shape::ResponseType,
	VQL,
	VQL::Model::Value::ModelValueEnum as Value,
};
