//! # LibraryMountain::Tile::Layer::Manual_Handle: manual Source tile layer

/// The manual `Source` tile layer: each surface id maps to its pure decision
/// function. `Handle` reaches this layer through `TileSet::First` under
/// `Surface_Generated` and directly without the generated tree.
pub(super) fn Fn(Surface: &str, Args: &str) -> Option<Result<String, String>> {
	if Surface == crate::VSCodeAPI::authentication::getAccounts::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::authentication::getAccounts::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::authentication::getSession::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::authentication::getSession::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface
		== crate::VSCodeAPI::commands::executeCommand::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::commands::executeCommand::Effect::Resolve::Fn(
				Args,
			),
		);
	}

	if Surface
		== crate::VSCodeAPI::commands::getCommands::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::commands::getCommands::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::debug::breakpoints::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::debug::breakpoints::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::env::appHost::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::appHost::Effect::Resolve::Fn(Args));
	}

	if Surface == crate::VSCodeAPI::env::appName::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::appName::Effect::Resolve::Fn(Args));
	}

	if Surface == crate::VSCodeAPI::env::appRoot::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::appRoot::Effect::Resolve::Fn(Args));
	}

	if Surface == crate::VSCodeAPI::env::asExternalUri::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::env::asExternalUri::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::env::isAppPortable::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::env::isAppPortable::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::env::isNewAppInstall::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::env::isNewAppInstall::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::env::language::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::language::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::env::logLevel::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::logLevel::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::env::machineId::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::machineId::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::env::remoteName::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::remoteName::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::env::sessionId::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::sessionId::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::env::shell::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::shell::Effect::Resolve::Fn(Args));
	}

	if Surface == crate::VSCodeAPI::env::uiKind::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::uiKind::Effect::Resolve::Fn(Args));
	}

	if Surface == crate::VSCodeAPI::env::uriScheme::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::env::uriScheme::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::extensions::all::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::extensions::all::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::languages::setLanguageConfiguration::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::languages::setLanguageConfiguration::Effect::Resolve::Fn(
				Args,
			),
		);
	}

	if Surface == crate::VSCodeAPI::languages::setTextDocumentLanguage::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::languages::setTextDocumentLanguage::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::scm::createSourceControl::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::scm::createSourceControl::Effect::Resolve::Fn(
				Args,
			),
		);
	}

	if Surface
		== crate::VSCodeAPI::tasks::taskExecutions::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::tasks::taskExecutions::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::window::createOutputChannel::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::window::createOutputChannel::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface
		== crate::VSCodeAPI::window::createTreeView::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::createTreeView::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::window::createWebviewPanel::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::window::createWebviewPanel::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface
		== crate::VSCodeAPI::window::showErrorMessage::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::showErrorMessage::Effect::Resolve::Fn(
				Args,
			),
		);
	}

	if Surface == crate::VSCodeAPI::window::showInformationMessage::Contract::SURFACE::Const {
		return Some(
			crate::VSCodeAPI::window::showInformationMessage::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::window::showInputBox::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::showInputBox::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::window::showNotebookDocument::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::window::showNotebookDocument::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface
		== crate::VSCodeAPI::window::showOpenDialog::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::showOpenDialog::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::window::showQuickPick::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::showQuickPick::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::window::showSaveDialog::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::showSaveDialog::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::window::showTextDocument::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::showTextDocument::Effect::Resolve::Fn(
				Args,
			),
		);
	}

	if Surface == crate::VSCodeAPI::window::showWarningMessage::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::window::showWarningMessage::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::window::showWorkspaceFolderPick::Contract::SURFACE::Const {
		return Some(
			crate::VSCodeAPI::window::showWorkspaceFolderPick::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::window::withProgress::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::window::withProgress::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::workspace::applyEdit::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::workspace::applyEdit::Effect::Relay::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::workspace::findFiles::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::workspace::findFiles::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::workspace::getConfiguration::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::workspace::getConfiguration::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface
		== crate::VSCodeAPI::workspace::isTrusted::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::workspace::isTrusted::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::workspace::name::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::workspace::name::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::workspace::openTextDocument::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::workspace::openTextDocument::Effect::Relay::Fn(
			Args,
		));
	}

	if Surface
		== crate::VSCodeAPI::workspace::rootPath::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::workspace::rootPath::Effect::Resolve::Fn(Args),
		);
	}

	if Surface == crate::VSCodeAPI::workspace::save::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::workspace::save::Effect::Resolve::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::workspace::saveAll::Contract::SURFACE::Const
	{
		return Some(crate::VSCodeAPI::workspace::saveAll::Effect::Relay::Fn(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::workspace::updateWorkspaceFolders::Contract::SURFACE::Const {
		return Some(
			crate::VSCodeAPI::workspace::updateWorkspaceFolders::Effect::Resolve::Fn(Args),
		);
	}

	if Surface
		== crate::VSCodeAPI::workspace::workspaceFile::Contract::SURFACE::Const
	{
		return Some(
			crate::VSCodeAPI::workspace::workspaceFile::Effect::Resolve::Fn(
				Args,
			),
		);
	}

	if Surface == crate::VSCodeAPI::workspace::workspaceFolders::Contract::SURFACE::Const {
		return Some(crate::VSCodeAPI::workspace::workspaceFolders::Effect::Resolve::Fn(
			Args,
		));
	}

	#[cfg(feature = "Surface_Generated")]
	{
		if Surface
			== crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::Contract::SURFACE::Const
		{
			return Some(
				crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::Resolve::Fn(
					Args,
				),
			);
		}
	}

	None
}
