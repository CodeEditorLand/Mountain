//! # LibraryMountain::IPC::ChannelServer::Protocol::Encode::EncodeInitialize: `ResponseType::Initialize` frame `[200]` + `undefined`

/// `ResponseType::Initialize` frame `[200]` + `undefined`.
pub fn Fn() -> Vec<u8> {
	VQL::Codec::WriteFrame::Fn(
		&VQL::Convert::Header::Fn(vec![VQL::Convert::Int::Fn(
			ResponseType::Initialize::Const,
		)]),
		&Value::Undefined,
	)
}

use crate::IPC::ChannelServer::{
	Protocol::Shape::ResponseType,
	VQL,
	VQL::Model::Value::ModelValueEnum as Value,
};
