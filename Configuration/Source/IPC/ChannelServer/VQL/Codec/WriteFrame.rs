//! # LibraryMountain::IPC::ChannelServer::VQL::Codec::WriteFrame: writes a `(header, body)` frame the way `ChannelClient.send` does

/// Writes a `(header, body)` frame the way `ChannelClient.send` does.
pub fn Fn(Header: &Value, Body: &Value) -> Vec<u8> {
	let mut Out = Vec::new();

	Serialize_Into(&mut Out, Header);

	Serialize_Into(&mut Out, Body);

	Out
}

use crate::IPC::ChannelServer::VQL::{
	Codec::SerializeInto::Fn as Serialize_Into,
	Model::Value::ModelValueEnum as Value,
};
