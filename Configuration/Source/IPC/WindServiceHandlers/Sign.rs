//! # Mountain::IPC::WindServiceHandlers::Sign: HMAC-SHA256 signing channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   `sign` channel methods the vanilla workbench calls:
//!   - `sign:sign(value)` → base64 HMAC-SHA256 of `value` under the profile
//!     signing key;
//!   - `sign:createNewMessage(value)` → `"<value>:<nonce>"` with a fresh
//!     random 64-bit hex nonce so the signature covers message freshness;
//!   - `sign:validate(value, signature)` → `true` when `signature` matches
//!     `sign(value)` (constant-time compare), also accepting the swapped
//!     `(signature, value)` order;
//!   - unknown `sign:*` commands return `None`.
//! - `Sign_With(Key, Value) -> String` and `Validate_With(Key, Value,
//!   Signature) -> bool`: pure HMAC helpers (inline-tested).
//! - `Key() -> Vec<u8>`: reads or creates a 32-byte key at
//!   `<data_dir>/Land/signing.key` (cached for the process; generated with
//!   `rand` when absent).
//! - `MUST` refuse malformed arguments with `Err("<method>: ...")`.
//!
//! ## Limits
//!
//! - Uses a symmetric HMAC key, not a public/private key pair; any process
//!   that can read the key file can forge signatures.
//! - When the key file cannot be read or created, falls back to an ephemeral
//!   random key (signatures do not survive a restart).
//! - Does not expire messages or track used signatures.

use std::sync::OnceLock;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::Value;

use sha2::{Digest, Sha256};

use crate::dev_log;

/// HMAC-SHA256 over `Value` with `Key` (RFC 2104, SHA-256 block size 64).
fn Hmac_Sha256(Key:&[u8], Value:&[u8]) -> [u8; 32] {

	let KeyBlock = if Key.len() > 64 {
		let Digest = Sha256::digest(Key);

		let mut Block = [0u8; 64];

		Block[..32].copy_from_slice(&Digest);

		Block
	} else {
		let mut Block = [0u8; 64];

		Block[..Key.len()].copy_from_slice(Key);

		Block
	};

	let mut InnerPad = [0x36u8; 64];

	let mut OuterPad = [0x5cu8; 64];

	for Index in 0..64 {
		InnerPad[Index] ^= KeyBlock[Index];

		OuterPad[Index] ^= KeyBlock[Index];
	}

	let mut Inner = Sha256::new();

	Inner.update(InnerPad);

	Inner.update(Value);

	let Inner_Hash = Inner.finalize();

	let mut Outer = Sha256::new();

	Outer.update(OuterPad);

	Outer.update(Inner_Hash);

	let Mut = Outer.finalize();

	let mut Out = [0u8; 32];

	Out.copy_from_slice(&Mut);

	Out
}

/// Constant-time byte comparison.
fn Constant_Time_Equal(Left:&[u8], Right:&[u8]) -> bool {

	if Left.len() != Right.len() {
		return false;
	}

	Left
		.iter()
		.zip(Right)
		.fold(0u8, |Acc, (A, B)| Acc | (A ^ B))

		== 0
}

/// Signs `Value` with `Key`, returning standard base64.
pub fn Sign_With(Key:&[u8], Value:&str) -> String {

	STANDARD.encode(Hmac_Sha256(Key, Value.as_bytes()))
}

/// Verifies `Signature` against `Value` under `Key`, in either argument order.
pub fn Validate_With(Key:&[u8], Value:&str, Signature:&str) -> bool {

	let Forward = Sign_With(Key, Value);

	if Constant_Time_Equal(Forward.as_bytes(), Signature.as_bytes()) {
		return true;
	}

	let Swapped = Sign_With(Key, Signature);

	Constant_Time_Equal(Swapped.as_bytes(), Value.as_bytes())
}

/// Appends `Nonce` to `Value` as `"<value>:<nonce>"`.
pub fn New_Message_With(Value:&str, Nonce:&str) -> String {

	format!("{}:{}", Value, Nonce)
}

/// Reads or creates the profile signing key.
pub fn Key() -> &'static Vec<u8> {

	static SigningKey:OnceLock<Vec<u8>> = OnceLock::new();

	SigningKey.get_or_init(|| {
		let Directory = dirs::data_dir().map(|Data| Data.join("Land"));

		if let Some(Directory) = Directory {
			let Path = Directory.join("signing.key");

			if let Ok(Bytes) = std::fs::read(&Path) {
				if Bytes.len() == 32 {
					return Bytes;
				}
			}

			let Generated: [u8; 32] = rand::random();

			if std::fs::create_dir_all(&Directory).is_ok()

				&& std::fs::write(&Path, Generated).is_ok()

			{
				return Generated.to_vec();
			}

			dev_log!(
				"ipc",

				"warn: [Sign] could not persist signing key at {}; using an \
				 ephemeral key",
				Path.display()
			);

			return Generated.to_vec();
		}

		rand::random::<[u8; 32]>().to_vec()
	})
}

/// Reads a string argument or `Err` naming the method and position.
fn Text_Argument(
	Method:&str,

	Arguments:&[Value],

	Index:usize,
) -> Result<String, String> {

	Arguments
		.get(Index)
		.and_then(Value::as_str)
		.map(str::to_string)
		.ok_or_else(|| format!("{}: argument {} must be a string", Method, Index))
}

/// Dispatches one `sign:*` command, or `None` for an unknown command.
pub fn Route(Command:&str, Arguments:&[Value]) -> Option<Result<Value, String>> {

	let Method = Command.trim_start_matches("sign:");

	match Method {
		"sign" => Some(
			Text_Argument(Method, Arguments, 0)
				.map(|Value| Value::String(Sign_With(Key(), &Value))),
		),

		"createNewMessage" => Some(Text_Argument(Method, Arguments, 0).map(|Value| {
			let Nonce = format!("{:016x}", rand::random::<u64>());

			Value::String(New_Message_With(&Value, &Nonce))
		})),

		"validate" => {
			let Value = match Text_Argument(Method, Arguments, 0) {
				Ok(Value) => Value,

				Err(Error) => return Some(Err(Error)),
			};

			let Signature = match Text_Argument(Method, Arguments, 1) {
				Ok(Signature) => Signature,

				Err(Error) => return Some(Err(Error)),
			};

			Some(Ok(Value::Bool(Validate_With(Key(), &Value, &Signature))))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	use serde_json::json;

	#[test]
	fn Sign_And_Validate_Use_Hmac_Sha256() {
		let Key = b"test-signing-key";

		let Signature = Sign_With(Key, "hello");

		assert!(Validate_With(Key, "hello", &Signature));

		assert!(Validate_With(Key, &Signature, "hello"));

		assert!(!Validate_With(Key, "hello", "not-a-signature"));

		assert!(!Validate_With(Key, "other", &Signature));

		// RFC 4231 test case 2 (key "Jefe", data "what do ya want for
		// nothing?") pins the HMAC construction.
		let Rfc = Sign_With(b"Jefe", "what do ya want for nothing?");

		assert_eq!(
			Rfc,

			STANDARD.encode([
				0x5b, 0xdc, 0xc1, 0x46, 0xbf, 0x60, 0x75, 0x4e, 0x6a, 0x04, 0x24,

				0x26, 0x08, 0x95, 0x75, 0xc7, 0x5a, 0x00, 0x3f, 0x08, 0x9d, 0x27,

				0x39, 0x83, 0x9d, 0xec, 0x58, 0xb9, 0x64, 0xec, 0x38, 0x43,
			])
		);

		let Message = New_Message_With("value", "abc123");

		assert_eq!(Message, "value:abc123");
	}

	#[test]
	fn Route_Answers_Sign_Methods() {
		let Signed = Route("sign:sign", &[json!("payload")])
			.expect("sign arm")
			.expect("sign ok");

		assert!(Signed.is_string());

		let Message = Route("sign:createNewMessage", &[json!("payload")])
			.expect("message arm")
			.expect("message ok");

		let Message = Message.as_str().expect("message string");

		assert!(Message.starts_with("payload:"));

		let Valid = Route("sign:validate", &[json!("payload"), Signed.clone()])
			.expect("validate arm")
			.expect("validate ok");

		assert_eq!(Valid, json!(true));

		let Invalid = Route(
			"sign:validate",

			&[json!("payload"), json!("not-a-signature")],
		)
		.expect("validate arm")
		.expect("validate ok");

		assert_eq!(Invalid, json!(false));

		assert!(Route("sign:unknown", &[]).is_none());

		assert!(
			Route("sign:sign", &[json!(42)])
				.expect("sign arm")
				.is_err()
		);
	}
}
