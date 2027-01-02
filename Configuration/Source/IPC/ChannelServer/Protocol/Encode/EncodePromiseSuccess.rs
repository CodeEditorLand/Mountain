//! # LibraryMountain::IPC::ChannelServer::Protocol::Encode::EncodePromiseSuccess: `ResponseType::PromiseSuccess` frame `[201, ID]` + JSON body

/// `ResponseType::PromiseSuccess` frame `[201, ID]` + JSON body.
pub fn Fn(ID: i64, Data: &serde_json::Value) -> Vec<u8> {
	VQL::Codec::WriteFrame::Fn(
		&VQL::Convert::Header::Fn(vec![
			VQL::Convert::Int::Fn(ResponseType::PromiseSuccess::Const),
			VQL::Convert::Int::Fn(ID),
		]),
		&VQL::Convert::FromJSON::Fn(Data),
	)
}

use crate::IPC::ChannelServer::{
	Protocol::Shape::ResponseType,
	VQL,
	VQL::Model::Value::ModelValueEnum as Value,
};
