//! # LibraryMountain::IPC::ChannelServer::VQL::Codec::SerializeInto: appends `Value` to `Out` in VQL form

/// Appends `Value` to `Out` in VQL form.
pub(in crate::IPC::ChannelServer::VQL) fn Fn(Out: &mut Vec<u8>, Value: &Value) {
	match Value {
		Value::Undefined => Out.push(DataType::Undefined::Const),

		Value::String(Text) => {
			Out.push(DataType::String::Const);

			Write_Varint(Out, Text.len() as u32);

			Out.extend_from_slice(Text.as_bytes());
		},

		Value::Buffer(Bytes) => {
			Out.push(DataType::Buffer::Const);

			Write_Varint(Out, Bytes.len() as u32);

			Out.extend_from_slice(Bytes);
		},

		Value::VSBuffer(Bytes) => {
			Out.push(DataType::VSBuffer::Const);

			Write_Varint(Out, Bytes.len() as u32);

			Out.extend_from_slice(Bytes);
		},

		Value::Array(Items) => {
			Out.push(DataType::Array::Const);

			Write_Varint(Out, Items.len() as u32);

			for Item in Items {
				Fn(Out, Item);
			}
		},

		Value::Object(JSON) => {
			let Text = JSON.to_string();

			Out.push(DataType::Object::Const);

			Write_Varint(Out, Text.len() as u32);

			Out.extend_from_slice(Text.as_bytes());
		},

		Value::Int(Number) => {
			Out.push(DataType::Int::Const);

			Write_Varint(Out, *Number as u32);
		},
	}
}

use crate::IPC::ChannelServer::VQL::{
	Codec::WriteVarint::Fn as Write_Varint,
	Model::{DataType, Value::ModelValueEnum as Value},
};
