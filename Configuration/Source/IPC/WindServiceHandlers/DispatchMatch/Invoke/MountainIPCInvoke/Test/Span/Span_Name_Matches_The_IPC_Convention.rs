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
