//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::Span::Only_Failed_Outcomes_Carry_The_Error_Suffix: only failed outcomes carry the `:error` suffix in IPC span names

#[test]
pub fn Fn() {
	assert_eq!(
		IPCSpanName::Fn("file:readFile", false),
		"land:mountain:ipc:file:readFile:error"
	);

	assert_eq!(
		IPCSpanName::Fn("environment:get", false),
		"land:mountain:ipc:environment:get:error"
	);

	assert!(
		!IPCSpanName::Fn("environment:get", true).ends_with(":error"),
		"successful fast-path spans keep the plain command name"
	);
}

use super::super::super::Span::IPCSpanName;
