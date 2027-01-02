//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Ungated_Families_Are_Classified_Without_A_Tier_Gate: ungated command families are classified as ungated without a tier gate

#[test]
pub fn Fn() {
	for UngatedWire in [
		"configuration:get",
		"environment:get",
		"workbench:getConfiguration",
		"workspaces:getRecentlyOpened",
		"workspaces:enterWorkspace",
		"workspaces:createUntitledWorkspace",
		"workspaces:deleteUntitledWorkspace",
		"workspaces:addRecentlyOpened",
		"workspaces:removeRecentlyOpened",
		"workspaces:clearRecentlyOpened",
		"commands:getAll",
		"commands:getCommands",
		"process:getPlatform",
		"workingCopy:isDirty",
		"themes:getActive",
		"window:getActiveWindowCount",
		"keybinding:add",
		"keybinding:resolve",
		"decorations:set",
		"decorations:clear",
		"decorations:getMany",
		"notification:show",
		"progress:begin",
		"scm:getSourceControls",
		"scm:setActiveProvider",
	] {
		assert_eq!(
			FamilyTierOf::Fn(UngatedWire),
			Some(FamilyTier::Enum::Ungated),
			"{UngatedWire} has no tier gate on the Echo path"
		);
	}
}

use super::super::super::DomainFastPath::{FamilyTier, FamilyTierOf};
