//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Policy: policy channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `policy:*`:
//!   - `policy:serialize()`: `{}` (no policies are registered in this host);
//!   - `policy:registerPolicyChange()`: acks `Policy:ChangeRegistered`;
//!   - unknown `policy:*` commands return `None`.
//! - `MUST` report an empty policy object rather than inventing policy values.
//!
//! ## Limits
//!
//! - Does not read or merge OS policy stores (that lives in the ManagedSettings
//!   handlers); this channel's policy registry is empty.
//! - Arguments are ignored.

/// Dispatches one `policy:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"policy:serialize" => Some(Ok(json!({}))),

		"policy:registerPolicyChange" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Policy:ChangeRegistered",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn Policy_Serializes_Empty() {
		assert_eq!(
			Route("policy:serialize", &[]).expect("serialize arm").unwrap(),

			json!({})
		);

		assert!(
			Route("policy:registerPolicyChange", &[])
				.expect("register arm")
				.is_ok()
		);

		assert!(Route("policy:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
