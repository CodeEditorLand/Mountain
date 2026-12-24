use crate::IPC::ChannelServer::VQL::Model::Value::Enum as Value;
use crate::IPC::ChannelServer::VQL::Codec::SerializeInto::Fn as Serialize_Into;


/// Writes a `(header, body)` frame the way `ChannelClient.send` does.
pub fn Fn(Header:&Value, Body:&Value) -> Vec<u8> {
	let mut Out = Vec::new();

	Serialize_Into(&mut Out, Header);

	Serialize_Into(&mut Out, Body);

	Out
}
