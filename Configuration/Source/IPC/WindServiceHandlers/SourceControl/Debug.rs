//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug: debug command router
//!
//! ## Contract
//!
//! - `route(_ApplicationHandle, RunTime, command, Arguments) ->
//!   Option<Result<Value, String>>`: handles `debug:startDebugging`,
//!   `debug:addBreakpoints`, `debug:removeBreakpoints`, `debug:getBreakpoints`,
//!   `debug:stopDebugging`, `debug:getSessions`, `debug:breakpoints`,
//!   `debug:activeDebugSession`, `debug:activeDebugConsole`,
//!   `debug:activeStackItem`, `debug:asDebugSourceUri`, the Grove dot
//!   registration/lifecycle methods (`debug.startDebugging`,
//!   `debug.stopDebugging`, `debug.registerDebugConfigurationProvider`,
//!   `debug.registerDebugAdapterDescriptorFactory`,
//!   `debug.registerDebugAdapterTrackerFactory` and their unregister spellings)
//!   and the `debug.onDid*` subscriptions.
//! - The Grove dot wires `debug.startDebugging` / `debug.stopDebugging` run the
//!   `Debug.Start` / `Debug.Stop` effects (session registration, optional DAP
//!   adapter spawn, teardown); the legacy colon wires `debug:startDebugging` /
//!   `debug:stopDebugging` only relay to Cocoon because stock
//!   `MainThreadDebugService` owns ext-host debug sessions.
//!   `debug.addBreakpoints` and `debug:removeBreakpoints` delegate to
//!   `Debug::ContractDebug` (one shared breakpoint store and fan-out path);
//!   `debug:getBreakpoints` and `debug:breakpoints` answer from the provider;
//!   active-session/stack/console queries answer from the provider state; the
//!   dot registration methods register through `Debug::ContractDebug` or the
//!   debug state; `debug:getSessions` relays to Cocoon (stock session list) and
//!   falls back to the provider's native sessions only when Cocoon returns no
//!   list.
//! - Unclaimed debug wires forward to Cocoon with a 10 s timeout and answer
//!   `null` when Cocoon is disconnected or the RPC fails.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Colon start/stop are relay-only and return `null` when Cocoon is
//!   disconnected; dot start/stop return the effect error.
//! - Non-array breakpoint arguments are ignored locally and not forwarded.
//! - `debug:asDebugSourceUri` handles `path` and `sourceReference` sources;
//!   other DAP source fields are passed through as-is.
//!
//! Cohesive mechanism: ForwardToCocoon, BreakpointEntries and route share the
//! debug wire contract; splitting would separate breakpoint parsing from the
//! arms that store its entries.

pub mod ForwardToCocoon;

pub mod HandleOf;

pub mod PayloadValue;

pub mod PayloadText;

pub mod PayloadHandle;

pub mod SourceURI;

pub mod BreakpointEntries;

pub mod route;

#[cfg(test)]
mod Test {
	/// Object and positional payloads yield their handles and text fields.
	#[test]
	fn ReadsDebugPayloads() {
		let Object = vec![json!({
			"handle": 4,
			"sessionId": "session-a",
			"type": "node",
		})];

		assert_eq!(PayloadHandle(&Object, "handle", 1), Some(4));

		assert_eq!(PayloadText(&Object, "sessionId", 0), "session-a");

		assert_eq!(PayloadText(&Object, "type", 0), "node");

		let Positional = vec![json!("node"), json!(8)];

		assert_eq!(PayloadHandle(&Positional, "handle", 1), Some(8));

		assert_eq!(PayloadText(&Positional, "type", 0), "node");

		assert_eq!(HandleOf(&json!(9)), Some(9));

		assert_eq!(HandleOf(&json!("10")), Some(10));

		assert_eq!(HandleOf(&json!({ "handle": 11 })), Some(11));
	}

	/// A DAP source resolves to a file URI or a sourceReference URI.
	#[test]
	fn BuildsDebugSourceURIs() {
		let Source = json!({ "name": "main.ts", "path": "C:\\work\\main.ts" });

		let FileURI = SourceURI(&Source, "");

		assert!(
			FileURI.as_str().is_some_and(|Text| {
				Text.starts_with("file://") && Text.contains("main.ts")
			}),
			"file source resolves: {FileURI}"
		);

		assert_eq!(
			SourceURI(&json!({ "sourceReference": 3 }), "session-a"),
			json!("debug:sourceReference?sourceReference=3&session=session-a")
		);

		assert_eq!(SourceURI(&json!({ "name": "none" }), ""), json!(null));
	}

	use serde_json::json;

	use super::{
		HandleOf::Fn as HandleOf,
		PayloadHandle::Fn as PayloadHandle,
		PayloadText::Fn as PayloadText,
		SourceURI::Fn as SourceURI,
	};
}
