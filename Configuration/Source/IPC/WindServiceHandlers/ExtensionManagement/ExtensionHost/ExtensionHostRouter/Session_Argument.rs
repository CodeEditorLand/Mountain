//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::ExtensionHostRouter::Session_Argument::Fn: Session_Argument

/// The session id of a close/reload/terminate call: `sessionId`/`id` on an
/// object argument, the first string argument, or the second when a window
/// context was prepended.
pub(super) fn Fn(Arguments:&[Value]) -> String {

	if let Some(Value::Object(Fields)) = Arguments.first() {
		if let Some(Text) = Fields
			.get("sessionId")
			.or_else(|| Fields.get("SessionID"))
			.or_else(|| Fields.get("id"))
			.and_then(Value::as_str)

		{
			return Text.to_string();
		}
	}

	if let Some(Text) = Arguments.first().and_then(Value::as_str) {
		return Text.to_string();
	}

	Arguments.get(1).and_then(Value::as_str).unwrap_or("").to_string()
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
