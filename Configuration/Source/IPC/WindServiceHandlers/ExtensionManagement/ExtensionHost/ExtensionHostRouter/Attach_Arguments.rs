//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::ExtensionHostRouter::Attach_Arguments::Fn: Attach_Arguments

/// Extracts the attach-session fields from either the positional
/// `[sessionId, port, subId, { pid, debugType }?]` shape or an object
/// `{ sessionId|id, port, subId, pid, debugType|type }`.
pub(super) fn Fn(
	Arguments:&[Value],
) -> (String, u64, String, Option<u32>, String) {

	if let Some(Value::Object(Fields)) = Arguments.first() {
		let Port = Fields.get("port").and_then(Value::as_u64).unwrap_or(0);

		let SubID = Fields
			.get("subId")
			.or_else(|| Fields.get("sub"))
			.and_then(Value::as_str)
			.unwrap_or("cocoon-main")
			.to_string();

		let PID =
			Fields.get("pid").and_then(Value::as_u64).map(|Each| Each as u32);

		let DebugType = Fields
			.get("debugType")
			.or_else(|| Fields.get("type"))
			.and_then(Value::as_str)
			.filter(|Each| !Each.is_empty())
			.unwrap_or("extensionHost")
			.to_string();

		return (
			Fields
				.get("sessionId")
				.or_else(|| Fields.get("id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string(),

			Port,

			SubID,

			PID,

			DebugType,
		);
	}

	let SessionID = ArgString(Arguments, 0);

	let Port = ArgU64(Arguments, 1);

	let SubID = ArgStringOr(Arguments, 2, "cocoon-main");

	let Extra = Arguments.get(3);

	let PID = Extra
		.and_then(|Each| {
			match Each {
				Value::Number(Number) => Number.as_u64(),

				Value::Object(Fields) => {
					Fields.get("pid").and_then(Value::as_u64)
				},

				_ => None,
			}
		})
		.map(|Each| Each as u32);

	(
		SessionID,

		Port,

		SubID,

		PID,

		Extra
			.and_then(|Each| Each.get("debugType").or_else(|| Each.get("type")))
			.and_then(Value::as_str)
			.filter(|Each| !Each.is_empty())
			.unwrap_or("extensionHost")
			.to_string(),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		ExtensionManagement::{
			Cocoon::ExtensionHostMessage::Fn as CocoonExtensionHostMessage,
			ExtensionHost::{
				DebugServiceClose::Dispatch::Fn::Fn as ExtensionHostDebugClose,
				DebugServiceReload::Dispatch::Fn::Fn as ExtensionHostDebugReload,
				StarterCreate::Fn::Fn as ExtensionHostStarterCreate,
				StarterGetExitInfo::Fn as ExtensionHostStarterGetExitInfo,
				StarterKill::Fn as ExtensionHostStarterKill,
				StarterStart::Fn as ExtensionHostStarterStart,
				StarterWaitForExit::Fn::Fn as ExtensionHostStarterWaitForExit,
			},
		},
		Shared::Utilities::Wire::JSONValueHelpers::{
			ArgString::Fn as ArgString,
			ArgStringOr::Fn as ArgStringOr,
			ArgU64::Fn as ArgU64,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
