//! # LibraryMountain::IPC::ReactorCommands::Decode::Fn: decode a wire and arguments into a typed command

/// Decodes a wire method string and its positional arguments into a typed
/// `Command`, driven by the descriptor table.
///
/// # Errors
///
/// Returns `Err(String)` when a required argument is missing or an argument
/// fails validation; returns `Ok(None)` when the wire is not one of the
/// descriptor-backed commands.
pub fn Fn(
	Wire:&str,

	Arguments:&[Value],
) -> Result<Option<Command::Enum>, String> {
	let Some(Descriptor) = super::super::Descriptor::Find::Fn(Wire) else {
		return Ok(None);
	};

	let mut Path:Option<String> = None;

	let mut Content:Option<Vec<u8>> = None;

	for Spec in Descriptor.args {
		let Raw = Argument::Fn(Spec, Arguments);

		let Some(Raw) = Raw else {
			if Spec.required {
				return Err(format!("Missing {}", Spec.name));
			}

			continue;
		};

		match DecodeArg::Fn(Spec, Raw)? {
			DecodedValue::Enum::Text(Decoded) => {
				if Spec.kind == ArgKind::Enum::Path {
					Path = Some(Decoded);
				}
			},

			DecodedValue::Enum::Bytes(Decoded) => {
				Content = Some(Decoded);
			},
		}
	}

	let Path = Path.unwrap_or_default();

	match Descriptor.channel {
		Channel::Enum::FileReadFile => {
			Ok(Some(Command::Enum::ReadFile { path:Path }))
		},

		Channel::Enum::FileStat => Ok(Some(Command::Enum::Stat { path:Path })),

		Channel::Enum::FileReaddir => {
			Ok(Some(Command::Enum::ReadDir { path:Path }))
		},

		Channel::Enum::FileExists => {
			Ok(Some(Command::Enum::Exists { path:Path }))
		},

		Channel::Enum::FileRealpath => {
			Ok(Some(Command::Enum::Realpath { path:Path }))
		},

		Channel::Enum::FileWriteFile => {
			let External = Arguments
				.first()
				.and_then(|Argument| Argument.get("external"))
				.and_then(Value::as_str)
				.map(str::to_string);

			Ok(Some(Command::Enum::WriteFile {
				path:Path,

				content:Content.unwrap_or_default(),

				external:External,
			}))
		},

		_ => Ok(None),
	}
}

use serde_json::Value;
use Common::IPC::Channel;

use super::{
	super::{Command, Descriptor::ArgKind},
	Argument,
	DecodeArg,
	DecodedValue,
};
