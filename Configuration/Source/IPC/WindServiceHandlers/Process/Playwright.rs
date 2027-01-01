//! # LibraryMountain::IPC::WindServiceHandlers::Process::Playwright: playwright channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `playwright:*`:
//!   - `__initialize`, `click`, `hover`, `drag`, `fill`, `select` ack
//!     `Playwright:<Method>`;
//!   - `screenshot`, `snapshot`, `evaluate` ack `Playwright:Screenshot`,
//!     `Playwright:Snapshot`, `Playwright:Evaluate` (each yielding `null`; no
//!     automation engine is attached);
//!   - unknown `playwright:*` commands return `None`.
//! - `MUST` acknowledge with `null` rather than fabricating screenshots or
//!   snapshots.
//!
//! ## Limits
//!
//! - Does not drive the webview or run browser automation.
//! - Arguments are ignored.

/// Dispatches one `playwright:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"playwright:__initialize" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Initialized",
				),
			))
		},

		"playwright:click" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Clicked",
				),
			))
		},

		"playwright:hover" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Hovered",
				),
			))
		},

		"playwright:drag" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Dragged",
				),
			))
		},

		"playwright:fill" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Filled",
				),
			))
		},

		"playwright:select" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Selected",
				),
			))
		},

		"playwright:screenshot" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Screenshot",
				),
			))
		},

		"playwright:snapshot" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Snapshot",
				),
			))
		},

		"playwright:evaluate" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Playwright:Evaluate",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn Playwright_Acks_And_Returns_Null_Media() {
		assert!(
			Route("playwright:__initialize", &[]).expect("init arm").is_ok()
		);

		assert!(Route("playwright:click", &[]).expect("click arm").is_ok());

		assert_eq!(
			Route("playwright:screenshot", &[])
				.expect("screenshot arm")
				.unwrap(),

			Value::Null
		);

		assert_eq!(
			Route("playwright:snapshot", &[]).expect("snapshot arm").unwrap(),

			Value::Null
		);

		assert_eq!(
			Route("playwright:evaluate", &[]).expect("evaluate arm").unwrap(),

			Value::Null
		);

		assert!(Route("playwright:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::Value;
