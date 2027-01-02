//! # LibraryMountain::IPC::ChannelServer::Protocol::Codec::HeaderInt: extracts an int from a header element

/// Extracts an int from a header element.
pub(in crate::IPC::ChannelServer::Protocol) fn Fn(
	Header: &Value,

	Index: usize,
) -> Result<i64, String> {
	match Header {
		Value::Array(Items) => {
			match Items.get(Index) {
				Some(Value::Int(Number)) => Ok(*Number),

				_ => Err(format!("protocol: header[{Index}] must be an int")),
			}
		},

		_ => Err("protocol: header must be an array".to_string()),
	}
}

use crate::IPC::ChannelServer::VQL::Model::Value::ModelValueEnum as Value;
