//! # Mountain::IPC::WindServiceHandlers::Playwright: playwright channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `playwright:*`:
//!   - `__initialize`, `click`, `hover`, `drag`, `fill`, `select` ack
//!     `Playwright:<Method>`;
//!   - `screenshot`, `snapshot`, `evaluate` → `null` (no automation engine is
//!     attached);
//!   - unknown `playwright:*` commands return `None`.
//! - `MUST` return `null` rather than fabricating screenshots or snapshots.
//!
//! ## Limits
//!
//! - Does not drive the webview or run browser automation.
//! - Arguments are ignored.

use serde_json::Value;

/// Dispatches one `playwright:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"playwright:__initialize" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Playwright:Initialized",
			)))
		},

		"playwright:click" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Playwright:Clicked",
			)))
		},

		"playwright:hover" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Playwright:Hovered",
			)))
		},

		"playwright:drag" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Playwright:Dragged",
			)))
		},

		"playwright:fill" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Playwright:Filled",
			)))
		},

		"playwright:select" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Playwright:Selected",
			)))
		},

		"playwright:screenshot"
		| "playwright:snapshot"
		| "playwright:evaluate" => Some(Ok(Value::Null)),

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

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
			Route("playwright:evaluate", &[]).expect("evaluate arm").unwrap(),
			Value::Null
		);

		assert!(Route("playwright:unknown", &[]).is_none());
	}
}
