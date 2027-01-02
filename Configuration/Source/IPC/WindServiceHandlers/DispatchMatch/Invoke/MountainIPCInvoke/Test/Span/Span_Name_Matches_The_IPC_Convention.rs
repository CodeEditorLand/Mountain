//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::Span::Span_Name_Matches_The_IPC_Convention: span name matches the convention

#[test]
pub fn Fn() {
	assert_eq!(
		IPCSpanName::Fn("file:readFile", true),
		"land:mountain:ipc:file:readFile"
	);

	assert_eq!(
		IPCSpanName::Fn("environment:get", true),
		"land:mountain:ipc:environment:get"
	);
}

use super::super::super::Span::IPCSpanName;
