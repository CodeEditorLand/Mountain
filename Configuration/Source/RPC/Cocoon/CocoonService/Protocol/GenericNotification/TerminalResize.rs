//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::TerminalResize: `terminal.resize` alias
//!
//! ## Contract
//!
//! - `RequestFrom::Fn(<Params>) -> ResizeTerminalRequest`: reads the terminal id
//!   from `terminalId` / `terminal_id` / `id` or `handle` (a number or a
//!   `terminal:<id>` string), `cols` / `columns` (default `80`) and `rows`
//!   (default `24`).
//! - `Fn(<Service>, <Params>)`: delegates to
//!   `RPC::CocoonService::Handler::Live::Terminal::ResizeTerminal::Fn` with the parsed
//!   request, so the PTY resizes and `sky://terminal/resize` fires.
//!
//! ## Limits
//!
//! - Does not validate the terminal id; a missing or unparsable id becomes `0`.
//! - The delegated handler clamps dimensions to at least `1` and casts them to
//!   `u16`.

/// Builds a `ResizeTerminalRequest` from legacy `terminal.resize` parameters.
pub mod RequestFrom;

/// Resize a terminal through the existing `ResizeTerminal` handler.
pub async fn Fn(Service:&Struct, Params:&Value) {
	let _ = crate::RPC::CocoonService::Handler::Live::Terminal::ResizeTerminal::Fn(
		Service,
		RequestFrom::Fn(Params),
	)
	.await;
}

#[cfg(test)]
mod Test {

	/// Reads the terminal id from the direct aliases first, then from
	/// `handle` (number or `terminal:<id>`), and defaults dimensions.
	#[test]
	fn reads_terminal_id_and_dimension_aliases() {
		let Direct = RequestFrom(&json!({
			"cols": 120,
			"rows": 40,
			"terminalId": 7
		}));

		assert_eq!(Direct.terminal_id, 7);

		assert_eq!(Direct.cols, 120);

		assert_eq!(Direct.rows, 40);

		let Aliased = RequestFrom(&json!({
			"columns": 90,
			"terminal_id": 3
		}));

		assert_eq!(Aliased.terminal_id, 3);

		assert_eq!(Aliased.cols, 90);

		assert_eq!(Aliased.rows, 24);

		let Handled = RequestFrom(&json!({ "handle": "terminal:42" }));

		assert_eq!(Handled.terminal_id, 42);

		assert_eq!(Handled.cols, 80);

		assert_eq!(Handled.rows, 24);

		let NumericHandle = RequestFrom(&json!({ "handle": 5 }));

		assert_eq!(NumericHandle.terminal_id, 5);

		let Empty = RequestFrom(&json!({}));

		assert_eq!(Empty.terminal_id, 0);

		assert_eq!(Empty.cols, 80);

		assert_eq!(Empty.rows, 24);
	}

	/// A direct id wins over `handle`, and an unparsable handle becomes 0.
	#[test]
	fn direct_id_precedence_and_unparsable_handle() {
		let Direct = RequestFrom(&json!({
			"handle": "terminal:1",
			"id": 9
		}));

		assert_eq!(Direct.terminal_id, 9);

		let Unparsable = RequestFrom(&json!({ "handle": "terminal:abc" }));

		assert_eq!(Unparsable.terminal_id, 0);
	}

	use serde_json::json;

	use super::RequestFrom::Fn as RequestFrom;
}

use serde_json::Value;
use Vine::Generated::ResizeTerminalRequest;

use crate::RPC::CocoonService::Struct;
