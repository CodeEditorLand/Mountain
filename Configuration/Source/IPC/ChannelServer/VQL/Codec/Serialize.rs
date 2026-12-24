use crate::IPC::ChannelServer::VQL::Model::Value::Enum as Value;
use crate::IPC::ChannelServer::VQL::Codec::SerializeInto::Fn as Serialize_Into;


/// Serializes one VQL value (equivalent of `serialize(writer, data)`).
pub fn Fn(Value:&Value) -> Vec<u8> {
	let mut Out = Vec::new();

	Serialize_Into(&mut Out, Value);

	Out
}
