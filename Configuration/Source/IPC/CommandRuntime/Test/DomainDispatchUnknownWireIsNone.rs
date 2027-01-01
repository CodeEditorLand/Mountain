//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchUnknownWireIsNone: uncovered wires stay on the default dispatcher

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use super::super::{Decode, Dispatch};
		use crate::IPC::CommandDescriptor::Find;

		for Unsupported in [
			"storage:getFallbackApplicationStorageItems",
			"terminal:layoutInfo",
			"decorations:get",
			"quickInput:showInputBox",
			"quickInput:showQuickPick",
			"workspaces:onDidChangeWorkspaceFolders",
			"workspaces:onDidChangeWorkspaceName",
			"output:append",
			"progress:report",
			"themes:getColorTheme",
			"commands:registerCommand",
			"commands:unregisterCommand",
			"commands:onDidRegisterCommand",
			"commands:onDidExecuteCommand",
			"tasks:fetchTasks",
			"tasks:taskExecutions",
			"auth:getSessions",
			"scm:createSourceControl",
			"debug:startDebugging",
			"debug:getSessions",
			"git:status",
			"file:readFile",
			"file:writeFile",
			"bogus:wire",
		] {
			assert!(
				Find::Fn(Unsupported).is_none(),
				"{Unsupported} is not in the descriptor table"
			);

			assert_eq!(
				Decode::Fn::Fn::<Slice::Domain>(Unsupported, &[json!("x")]),
				Ok(None),
				"{Unsupported} does not decode"
			);

			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(Unsupported, &[json!("x")])
					.await,
				None,
				"{Unsupported} must fall through to the default dispatcher"
			);
		}
	});
}

use crate::IPC::CommandRuntime::Slice;
