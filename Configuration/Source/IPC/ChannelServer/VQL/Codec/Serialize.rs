//! # LibraryMountain::IPC::ChannelServer::VQL::Codec::Serialize: serializes one VQL value (equivalent of `serialize(writer, data)`)

/// Serializes one VQL value (equivalent of `serialize(writer, data)`).
pub fn Fn(Value: &Value) -> Vec<u8> {
	let mut Out = Vec::new();

	Serialize_Into(&mut Out, Value);

	Out
}

use crate::IPC::ChannelServer::VQL::{
	Codec::SerializeInto::Fn as Serialize_Into,
	Model::Value::ModelValueEnum as Value,
};
