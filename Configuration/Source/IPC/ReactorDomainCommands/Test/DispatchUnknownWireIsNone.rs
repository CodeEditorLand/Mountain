//! # LibraryMountain::IPC::ReactorDomainCommands::Test::DispatchUnknownWireIsNone: uncovered wires stay on the default dispatcher

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use super::super::{Decode, Descriptor::Find, Dispatch};

		for Unsupported in [
			"workspaces:enterWorkspace",
			"workspaces:createUntitledWorkspace",
			"workspaces:deleteUntitledWorkspace",
			"workspaces:addRecentlyOpened",
			"workspaces:removeRecentlyOpened",
			"workspaces:clearRecentlyOpened",
			"storage:getFallbackApplicationStorageItems",
			"terminal:layoutInfo",
			"localPty:start",
			"localPty:setActive",
			"localPty:freePortKillProcess",
			"localPty:reviveTerminalProcesses",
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
			"debug:asDebugSourceUri",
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
				Decode::Fn::Fn(Unsupported, &[json!("x")]),
				Ok(None),
				"{Unsupported} does not decode"
			);

			assert_eq!(
				Dispatch::Try::Fn(Unsupported, &[json!("x")]).await,
				None,
				"{Unsupported} must fall through to the default dispatcher"
			);
		}
	});
}
