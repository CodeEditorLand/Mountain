//! # LibraryMountain::IPC::ReactorDomainCommands::Test::PlanCapabilitiesCovered: plan covers every descriptor row

#[test]
fn Fn() {

	use Reactor::Capability::{Capability, Route};

	use super::super::{Descriptor::All, Plan as CommandPlan};

	let Available = CommandPlan::Available::Fn();

	assert_eq!(Available.len(), All::Fn().len());

	assert_eq!(Available.len(), 161);

	let Current = CommandPlan::Current::Fn();

	assert!(std::ptr::eq(Current, CommandPlan::Current::Fn()));

	let Coverage = Current.coverage();

	assert_eq!(Coverage.total, 161);

	assert_eq!(Coverage.available, 161);

	assert_eq!(Coverage.missing, 0);

	assert_eq!(Coverage.fallback, 0);

	assert_eq!(Coverage.legacy, 0);

	assert_eq!(Coverage.degraded, 0);

	assert_eq!(Coverage.unavailable, 0);

	assert!(Coverage.missing_capabilities.is_empty());

	let Requirements = CommandPlan::Requirements::Fn();

	assert_eq!(Requirements.len(), All::Fn().len());

	for (Requirement, Descriptor) in Requirements.iter().zip(All::Fn().iter()) {
		assert_eq!(Requirement.capability, Descriptor.capability);

		assert_eq!(Requirement.fallback, Descriptor.fallback);

		assert_eq!(Descriptor.fallback, Reactor::Capability::Fallback::Legacy);

		assert!(Available.contains(Descriptor.capability));

		assert_eq!(Current.resolve(Descriptor.capability), Some(Route::Native));
	}

	// Uncovered wires have no capability in the plan.
	assert_eq!(
		Current.resolve(Capability::new("terminal.create")),

		Some(Route::Native)
	);

	assert_eq!(
		Current.resolve(Capability::new("localPty.getProfiles")),

		Some(Route::Native)
	);

	assert_eq!(
		Current.resolve(Capability::new("process.getPlatform")),

		Some(Route::Native)
	);

	assert_eq!(
		Current.resolve(Capability::new("window.getActiveWindowCount")),

		Some(Route::Native)
	);

	assert_eq!(Current.resolve(Capability::new("terminal.layoutInfo")), None);

	assert_eq!(
		Current.resolve(Capability::new("localPty.start")),

		Some(Route::Native)
	);

	assert_eq!(
		Current.resolve(Capability::new("localPty.getCwd")),

		Some(Route::Native)
	);

	assert_eq!(
		Current.resolve(Capability::new("localPty.setCwd")),

		Some(Route::Native)
	);

	assert_eq!(Current.resolve(Capability::new("decorations.get")), None);

	assert_eq!(
		Current.resolve(Capability::new("output.create")),

		Some(Route::Native)
	);

	for Covered in [
		"commands.getAll",

		"commands.getCommands",

		"commands.execute",

		"commands.executeCommand",

		"debug.asDebugSourceUri",

		"decorations.clear",

		"decorations.getMany",

		"decorations.set",

		"git.cancel",

		"git.checkout",

		"git.clone",

		"git.exec",

		"git.fetch",

		"git.isAvailable",

		"git.pull",

		"git.push",

		"git.revListCount",

		"git.revParse",

		"keybinding.add",

		"keybinding.evaluateWhen",

		"keybinding.getAll",

		"keybinding.lookup",

		"keybinding.remove",

		"keybinding.resolve",

		"localPty.acceptDetachInstanceReply",

		"localPty.attachToProcess",

		"localPty.clearBuffer",

		"localPty.detachFromProcess",

		"localPty.getCwd",

		"localPty.getInitialCwd",

		"localPty.getRevivedPtyNewId",

		"localPty.getWslPath",

		"localPty.installAutoReply",

		"localPty.refreshProperty",

		"localPty.requestDetachInstance",

		"localPty.sendSignal",

		"localPty.setNextCommandId",

		"localPty.setParentWindow",

		"localPty.setUnicodeVersion",

		"localPty.shutdownAll",

		"localPty.uninstallAllAutoReplies",

		"localPty.freePortKillProcess",

		"localPty.reviveTerminalProcesses",

		"localPty.setActive",

		"localPty.setCwd",

		"localPty.setInteracted",

		"localPty.setShellIntegrationActive",

		"localPty.shellExecutionEnd",

		"localPty.shellExecutionStart",

		"localPty.start",

		"localPty.updateProperty",

		"workspaces.addRecentlyOpened",

		"workspaces.clearRecentlyOpened",

		"workspaces.createUntitledWorkspace",

		"workspaces.deleteUntitledWorkspace",

		"workspaces.enterWorkspace",

		"workspaces.removeRecentlyOpened",

		"themes.set",

		"debug.addBreakpoints",

		"debug.getBreakpoints",

		"debug.removeBreakpoints",

		"notification.endProgress",

		"notification.show",

		"notification.showProgress",

		"notification.updateProgress",

		"output.appendLine",

		"output.clear",

		"output.dispose",

		"output.replace",

		"output.show",

		"progress.begin",

		"progress.end",

		"scm.getSourceControls",

		"scm.setActiveProvider",

		"tasks.executeTask",

		"tasks.getTaskExecution",

		"tasks.getTasks",

		"themes.getActive",

		"themes.list",

		"window.setTitle",

		"workingCopy.getAllDirty",

		"workingCopy.getDirtyCount",

		"workingCopy.isDirty",

		"workingCopy.setDirty",
	] {
		assert_eq!(
			Current.resolve(Capability::new(Covered)),

			Some(Route::Native),

			"{Covered} must be a native descriptor capability"
		);
	}

	// Provider-relay wires whose Echo arms forward to Cocoon (auth:*,
	// scm:createSourceControl, the debug relay wires, decorations:get), the
	// Task router wires without a Vocabulary/Channel constant
	// (tasks:fetchTasks, tasks:taskExecutions) and the high-frequency
	// shadowed wires stay outside this descriptor table.
	for Uncovered in [
		"commands.registerCommand",

		"output.append",

		"progress.report",

		"themes.getColorTheme",

		"scm.createSourceControl",

		"debug.startDebugging",

		"debug.stopDebugging",

		"debug.getSessions",

		"decorations.get",

		"tasks.fetchTasks",

		"tasks.taskExecutions",

		"git.status",

		"auth.getSessions",

		"auth.createSession",

		"quickInput.showInputBox",

		"quickInput.showQuickPick",
	] {
		assert_eq!(
			Current.resolve(Capability::new(Uncovered)),

			None,

			"{Uncovered} must stay on the default dispatcher"
		);
	}

	assert_eq!(Current.resolve(Capability::new("nonexistent")), None);

	// Every compiled capability id is listed once, sorted by the set.
	let IDs:Vec<Capability> = Available.iter().collect();

	assert_eq!(IDs.len(), 161);

	for Pair in IDs.windows(2) {
		assert!(
			Pair[0] < Pair[1],

			"available capabilities must be sorted and unique"
		);
	}
}
