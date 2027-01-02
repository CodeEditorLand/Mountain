//! # LibraryMountain::IPC::ChannelServer::Protocol::Encode::EncodeCancel: client-bound cancel/dispose frame `[Type, ID]` + `undefined`

/// Client-bound cancel/dispose frame `[Type, ID]` + `undefined`.
pub fn Fn(Type: i64, ID: i64) -> Vec<u8> {
	VQL::Codec::WriteFrame::Fn(
		&VQL::Convert::Header::Fn(vec![
			VQL::Convert::Int::Fn(Type),
			VQL::Convert::Int::Fn(ID),
		]),
		&Value::Undefined,
	)
}

use crate::IPC::ChannelServer::{
	Protocol::Shape::ResponseType,
	VQL,
	VQL::Model::Value::ModelValueEnum as Value,
};
