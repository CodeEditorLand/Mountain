//! # LibraryMountain::IPC::ChannelServer::VQL::Codec::Deserialize: deserializes one VQL value at `*Pos` (equivalent of `deserialize(reader)`)

/// Deserializes one VQL value at `*Pos` (equivalent of `deserialize(reader)`).
///
/// # Errors
///
/// Returns `Err` for a truncated buffer, an unknown DataType tag, invalid
/// UTF-8 or invalid JSON text.
pub fn Fn(Bytes: &[u8], Pos: &mut usize) -> Result<Value, String> {
	let Tag = *Bytes
		.get(*Pos)
		.ok_or_else(|| "vql: truncated value tag".to_string())?;

	*Pos += 1;

	match Tag {
		DataType::Undefined::Const => Ok(Value::Undefined),

		DataType::String::Const => {
			let Length = Read_Varint(Bytes, Pos)? as usize;

			let Slice = Bytes
				.get(*Pos..*Pos + Length)
				.ok_or_else(|| "vql: truncated string".to_string())?;

			*Pos += Length;

			Ok(Value::String(
				M!((std::str::from_utf8(Slice)) |> Context("vql: invalid utf8"))?
					.to_string(),
			))
		},

		DataType::Buffer::Const | DataType::VSBuffer::Const => {
			let Length = Read_Varint(Bytes, Pos)? as usize;

			let Slice = Bytes
				.get(*Pos..*Pos + Length)
				.ok_or_else(|| "vql: truncated buffer".to_string())?;

			*Pos += Length;

			if Tag == DataType::Buffer::Const {
				Ok(Value::Buffer(Slice.to_vec()))
			} else {
				Ok(Value::VSBuffer(Slice.to_vec()))
			}
		},

		DataType::Array::Const => {
			let Length = Read_Varint(Bytes, Pos)? as usize;

			let mut Items = Vec::with_capacity(Length.min(1024));

			for _ in 0..Length {
				Items.push(Deserialize(Bytes, Pos)?);
			}

			Ok(Value::Array(Items))
		},

		DataType::Object::Const => {
			let Length = Read_Varint(Bytes, Pos)? as usize;

			let Slice = Bytes
				.get(*Pos..*Pos + Length)
				.ok_or_else(|| "vql: truncated object".to_string())?;

			*Pos += Length;

			Ok(Value::Object({
				let Text = M!(
					(std::str::from_utf8(Slice))
						|> Context("vql: invalid object utf8")
				)?;

				let Limit = Hosted::Boundary::Limit::Default();

				let Eliminated: serde_json::Value =
					Hosted::Boundary::Decode::Fn(Text, &Limit).map_err(
						|Error| format!("vql: invalid object json: {Error}"),
					)?;

				Eliminated
			}))
		},

		DataType::Int::Const => Ok(Value::Int(Read_Varint(Bytes, Pos)? as i64)),

		Other => Err(format!("vql: unknown data type {Other}")),
	}
}

use crate::IPC::ChannelServer::VQL::{
	Codec::{Deserialize::Fn as Deserialize, ReadVarint::Fn as Read_Varint},
	Model::{DataType, Value::ModelValueEnum as Value},
};
