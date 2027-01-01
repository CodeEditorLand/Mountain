//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign: HMAC-SHA256 signing channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   `sign` channel methods the vanilla workbench calls:
//!   - `sign:sign(value)` → base64 HMAC-SHA256 of `value` under the profile
//!     signing key;
//!   - `sign:createNewMessage(value)` → `"<value>:<nonce>"` with a fresh random
//!     64-bit hex nonce so the signature covers message freshness;
//!   - `sign:validate(value, signature)` → `true` when `signature` matches
//!     `sign(value)` (constant-time compare), also accepting the swapped
//!     `(signature, value)` order;
//!   - unknown `sign:*` commands return `None`.
//! - `Sign_With(Key, Value) -> String` and `Validate_With(Key, Value,
//!   Signature) -> bool`: pure HMAC-SHA256 helpers over the one
//!   `Hosted::Digest::HMAC` owner (inline-tested).
//! - `Key() -> Vec<u8>`: reads or creates a 32-byte key at
//!   `<data_dir>/Land/signing.key` (cached for the process; generated with
//!   `rand` when absent).
//! - `MUST` refuse malformed arguments with `Err("<method>: ...")`.
//!
//! ## Limits
//!
//! - Uses a symmetric HMAC key, not a public/private key pair; any process that
//!   can read the key file can forge signatures.
//! - When the key file cannot be read or created, falls back to an ephemeral
//!   random key (signatures do not survive a restart).
//! - Does not expire messages or track used signatures.

#[path = "Sign/Constant_Time_Equal.rs"]
mod Constant_Time_Equal;

#[path = "Sign/Sign_With.rs"]
mod Sign_With;

#[path = "Sign/Validate_With.rs"]
mod Validate_With;

#[path = "Sign/New_Message_With.rs"]
mod New_Message_With;

#[path = "Sign/Key.rs"]
mod Key;

/// Dispatches one `sign:*` command, or `None` for an unknown command.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	let Method = Command.trim_start_matches("sign:");

	match Method {
		"sign" => {
			Some(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::Text(
					Arguments, 0, Method,
				)
				.map(|Value| Value::String(Sign_With::Fn(Key::Fn(), &Value))),
			)
		},

		"createNewMessage" => {
			Some(
				crate::IPC::WindServiceHandlers::Dispatch::Arguments::Text(
					Arguments, 0, Method,
				)
				.map(|Value| {
					let Nonce = format!("{:016x}", rand::random::<u64>());

					Value::String(New_Message_With::Fn(&Value, &Nonce))
				}),
			)
		},

		"validate" => {
			let Value =
				match crate::IPC::WindServiceHandlers::Dispatch::Arguments::Text(
					Arguments, 0, Method,
				) {
					Ok(Value) => Value,

					Err(Error) => return Some(Err(Error)),
				};

			let Signature =
				match crate::IPC::WindServiceHandlers::Dispatch::Arguments::Text(
					Arguments, 1, Method,
				) {
					Ok(Signature) => Signature,

					Err(Error) => return Some(Err(Error)),
				};

			Some(Ok(Value::Bool(Validate_With::Fn(
				Key::Fn(),

				&Value,

				&Signature,
			))))
		},

		_ => None,
	}
}

#[cfg(test)]
#[path = "Sign/Test.rs"]
mod Test;

use serde_json::Value;

pub use Sign_With::Fn as Sign_With;

pub use Validate_With::Fn as Validate_With;

pub use New_Message_With::Fn as New_Message_With;

pub use Key::Fn as Key;
