//! # LibraryMountain::IPC::ChannelServer::Protocol::Codec::HeaderString: extracts a string from a header element

/// Extracts a string from a header element.
pub(in crate::IPC::ChannelServer::Protocol) fn Fn(
	Header: &Value,

	Index: usize,
) -> Result<String, String> {
	match Header {
		Value::Array(Items) => {
			match Items.get(Index) {
				Some(Value::String(Text)) => Ok(Text.clone()),

				_ => Err(format!("protocol: header[{Index}] must be a string")),
			}
		},

		_ => Err("protocol: header must be an array".to_string()),
	}
}

use crate::IPC::ChannelServer::VQL::Model::Value::ModelValueEnum as Value;
