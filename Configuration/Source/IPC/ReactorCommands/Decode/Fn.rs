//! # LibraryMountain::IPC::ReactorCommands::Decode::Fn: decode a wire and arguments into a typed command
//!
//! ## Contract
//!
//! - `Fn(wire, arguments)` looks up the descriptor and validates every declared
//!   argument in descriptor order; `Ok(None)` means the wire is unsupported.
//! - Path and String arguments are collected in declaration order (`source`
//!   then `target` for the two-path commands); Content decodes to bytes and an
//!   optional Bool flag decodes to `false` when absent or non-boolean.
//!
//! ## Limits
//!
//! - Only the channel variants in the descriptor table are mapped to typed
//!   commands; any other channel returns `Ok(None)`.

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

	let mut Texts:Vec<String> = Vec::new();

	let mut Content:Option<Vec<u8>> = None;

	let mut Flag:Option<bool> = None;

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
				if Spec.kind == ArgKind::Enum::Path
					|| Spec.kind == ArgKind::Enum::String
				{
					Texts.push(Decoded);
				}
			},

			DecodedValue::Enum::Bytes(Decoded) => {
				Content = Some(Decoded);
			},

			DecodedValue::Enum::Bool(Decoded) => {
				Flag = Some(Decoded);
			},
		}
	}

	let mut Texts = Texts.into_iter();

	let Path = Texts.next().unwrap_or_default();

	let Target = Texts.next().unwrap_or_default();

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

		Channel::Enum::FileDelete => {
			Ok(Some(Command::Enum::Delete {
				path:Path,

				recursive:Flag.unwrap_or(false),
			}))
		},

		Channel::Enum::FileRename => {
			Ok(Some(Command::Enum::Rename { source:Path, target:Target }))
		},

		Channel::Enum::FileMove => {
			Ok(Some(Command::Enum::Move { source:Path, target:Target }))
		},

		Channel::Enum::FileMkdir => {
			Ok(Some(Command::Enum::Mkdir { path:Path }))
		},

		Channel::Enum::FileCopy => {
			Ok(Some(Command::Enum::Copy { source:Path, target:Target }))
		},

		Channel::Enum::FileCloneFile => {
			Ok(Some(Command::Enum::CloneFile { source:Path, target:Target }))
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
