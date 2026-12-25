//! # LibraryMountain::Command::Bootstrap::Registration::RegisterWorkbenchRelayCommands: relay route registration
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationState>, Option<&Arc<dyn CommandRelay::Trait>>)`:
//!   inserts every workbench-internal `_workbench.*` command id into the
//!   command registry as `CommandHandler::Enum::Relay`.
//! - `MUST` register nothing when `Relay` is `None`: absence stays absence.
//!
//! ## Limits
//!
//! - Compiled only where `Capability/CommandRelay` is composed: the relay
//!   handler variant does not exist in a headless build.

/// Registers the workbench-internal commands that Sky's own command service
/// owns as relay routes.
///
/// Only compiled and called where `Capability/CommandRelay` is composed: the
/// relay handler variant does not exist in a headless build. A composition
/// that supplies no relay registers nothing, so absence stays absence.
#[Rail::when("Capability/CommandRelay")]
pub(in crate::Command::Bootstrap) fn Fn(
	ApplicationState:&Arc<ApplicationState>,

	Relay:Option<&Arc<dyn crate::Command::Relay::CommandRelay::Trait>>,
) {
	let Some(Relay) = Relay else {
		return;
	};

	for Command in [
		crate::Command::Registry::ID::_workbench_action_chat_localModel_noticeAction,

		crate::Command::Registry::ID::_workbench_action_chat_localModel_readyOfferLoad,

		crate::Command::Registry::ID::_workbench_action_chat_localModel_readyOfferNotNow,

		crate::Command::Registry::ID::_workbench_action_openCopilotSurvey,

		crate::Command::Registry::ID::_workbench_open,

		crate::Command::Registry::ID::_workbench_diff,

		crate::Command::Registry::ID::_workbench_openWith,

		crate::Command::Registry::ID::_workbench_getRecentlyOpened,

		crate::Command::Registry::ID::_workbench_getUntitledDocumentID,

		crate::Command::Registry::ID::_workbench_fetchJSON,

		crate::Command::Registry::ID::_workbench_changes,

		crate::Command::Registry::ID::_workbench_openUserSettingsEditor,

		crate::Command::Registry::ID::_workbench_openMultiDiffEditor,

		crate::Command::Registry::ID::_workbench_openScmMultiDiffEditor,

		crate::Command::Registry::ID::_workbench_editSessions_actions_continueEditSession,

		crate::Command::Registry::ID::_workbench_editSessions_actions_continueEditSession_openLocalFolder,

		crate::Command::Registry::ID::_workbench_editor_configureDefaultEditor,

		crate::Command::Registry::ID::_workbench_extensions_action_cleanUpExtensionsFolder,

		crate::Command::Registry::ID::_workbench_whenAccountPolicySettled,

		crate::Command::Registry::ID::_workbench_action_openFolderSettings,

		crate::Command::Registry::ID::_workbench_revertAllDirty,

		crate::Command::Registry::ID::_workbench_addToRecentlyOpened,

		crate::Command::Registry::ID::_workbench_removeFromRecentlyOpened,

		crate::Command::Registry::ID::_workbench_captureSyntaxTokens,

		crate::Command::Registry::ID::_workbench_colorizeTextMateTokens,

		crate::Command::Registry::ID::_workbench_captureTreeSitterSyntaxTokens,
	] {
		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(
				Command.to_string(),

				CommandHandler::Enum::Relay(Arc::clone(Relay)),
			);
	}
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	Environment::CommandProvider::Types::CommandHandler,
};
