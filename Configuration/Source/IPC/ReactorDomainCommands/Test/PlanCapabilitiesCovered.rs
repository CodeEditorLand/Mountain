//! # LibraryMountain::IPC::ReactorDomainCommands::Test::PlanCapabilitiesCovered: plan covers every descriptor row

#[test]
fn Fn() {
	use Reactor::Capability::{Capability, Route};

	use super::super::{Descriptor::All, Plan as CommandPlan};

	let Available = CommandPlan::Available::Fn();

	assert_eq!(Available.len(), All::Fn().len());

	assert_eq!(Available.len(), 120);

	let Current = CommandPlan::Current::Fn();

	assert!(std::ptr::eq(Current, CommandPlan::Current::Fn()));

	let Coverage = Current.coverage();

	assert_eq!(Coverage.total, 120);

	assert_eq!(Coverage.available, 120);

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

	assert_eq!(Current.resolve(Capability::new("localPty.start")), None);

	assert_eq!(Current.resolve(Capability::new("localPty.getCwd")), None);

	assert_eq!(Current.resolve(Capability::new("localPty.setCwd")), None);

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
		"decorations.clear",
		"decorations.getMany",
		"decorations.set",
		"keybinding.add",
		"keybinding.evaluateWhen",
		"keybinding.getAll",
		"keybinding.lookup",
		"keybinding.remove",
		"keybinding.resolve",
		"localPty.attachToProcess",
		"localPty.detachFromProcess",
		"localPty.getRevivedPtyNewId",
		"localPty.installAutoReply",
		"localPty.refreshProperty",
		"localPty.uninstallAllAutoReplies",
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

	// Provider-relay, side-effectful execute and high-frequency shadowed wires
	// stay outside this descriptor table.
	for Uncovered in [
		"commands.registerCommand",
		"output.append",
		"progress.report",
		"themes.getColorTheme",
		"scm.createSourceControl",
		"debug.startDebugging",
		"debug.stopDebugging",
		"debug.getSessions",
		"tasks.executeTask",
		"auth.getSessions",
	] {
		assert_eq!(
			Current.resolve(Capability::new(Uncovered)),
			None,
			"{Uncovered} must stay on the default dispatcher"
		);
	}

	assert_eq!(
		Current.resolve(Capability::new("workspaces.addRecentlyOpened")),
		None
	);

	assert_eq!(Current.resolve(Capability::new("nonexistent")), None);

	// Every compiled capability id is listed once, sorted by the set.
	let Ids:Vec<Capability> = Available.iter().collect();

	assert_eq!(Ids.len(), 120);

	for Pair in Ids.windows(2) {
		assert!(
			Pair[0] < Pair[1],
			"available capabilities must be sorted and unique"
		);
	}
}
