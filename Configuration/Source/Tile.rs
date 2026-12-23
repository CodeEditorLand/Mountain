//! # LibraryMountain::Tile: the manual tile registry
//!
//! ## Contract
//!
//! - `TILES`: every manual tile surface id in sorted order.
//! - `Known(Surface) -> bool`: whether a manual tile serves `Surface`.
//! - `Evidence_Of(Surface) -> &'static [&'static str]`: the tile's borrowed
//!   `file:line` evidence rows, empty when no manual tile serves `Surface`.
//! - `Family_Evidence() -> [&'static [&'static str]; 2]`: the family tiles'
//!   borrowed evidence rows (`RPC::Family`, `Relay`).
//! - `Evidence_Errors(MountainRoot) -> Vec<String>`: checks every manual tile
//!   and family `EVIDENCE` row names an existing `.rs` file, a line inside that
//!   file and a non-empty symbol description; empty when every row resolves.
//! - `Path_Errors(MountainRoot) -> Vec<String>`: checks every manual tile's
//!   `Path::SourceFile(Surface)` exists and `Path::FromSource` round-trips the
//!   surface id; empty when the manual tree matches
//!   `Configuration/Source/<Surface>.rs`.
//! - `Handle(Surface, Args) -> Option<Result<String, String>>`: composes the
//!   manual `Tile::TILES` layer and the `RPC::Family` layer through
//!   `TileSet::First`: returns `Some(tile decision)` when `Surface` is in the
//!   manual layer, `Some(RPC::Family::Handle(Surface, Args))` for any
//!   `ExtHostRPC/...` surface under `Water_Generated`, and `None` otherwise, so
//!   dispatch precedence is manual -> RPC family -> Override -> Generated ->
//!   Relay (Passthrough fallback, applied by `ProviderLookup::Handle`).
//! - `Dispatch(Surface, Args) -> Result<String, String>`: the runtime call
//!   boundary used by the IPC/RPC handlers. Under `Water_Generated` it is
//!   `ProviderLookup::Handle(Surface, Args)` (full registry precedence);
//!   without the generated tree it falls back to `Handle` (manual tiles) and
//!   `Relay::Relay`.
//! - `MUST` compare against each tile's `SURFACE` const, never a duplicated
//!   string literal.
//! - Refuses nothing: `None` means "no manual tile" (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `TILES`, `Known`, `Evidence_Of`, `Family_Evidence`, `Evidence_Errors`,
//!   `Path_Errors` and the `RPC::Family` branch require `Water_Generated` (the
//!   generated tree); `Handle` and `Dispatch` compile in both feature sets
//!   (`Handle` composes through `TileSet::First` under `Water_Generated` and
//!   calls the manual layer directly without it).
//! - The `VSCodeAPI` tile modules are declared in `Library.rs` under
//!   `VSCodeAPI` with files under `Configuration/Source/VSCodeAPI/`, so their
//!   layout matches `Path::SourceFile(Surface)`; `TILES`, `Known`,
//!   `Evidence_Of` and `Handle` cover every declared tile. The five tiles that
//!   were previously declared here with `#[path]` are re-exported above so
//!   `Tile::<name>` paths stay stable.
//! - Pure decision only: the caller performs the transport side effects.
//! - `Evidence_Errors` checks the file and line range, not the semantic truth
//!   of the description text.

// The manual `VSCodeAPI` tile modules are declared in `Library.rs` under
// `VSCodeAPI`; re-export the five that used to be declared here with `#[path]`
// so `Tile::<name>` paths stay stable for callers and tests.
pub use crate::VSCodeAPI::{
	commands::getCommands,
	window::{showErrorMessage, showWarningMessage},
	workspace::{applyEdit, saveAll},
};

/// Every manual tile surface id, sorted.
#[cfg(feature = "Water_Generated")]
pub const TILES:[&str; 51] = [
	crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::SURFACE,
	crate::VSCodeAPI::authentication::getAccounts::SURFACE,
	crate::VSCodeAPI::authentication::getSession::SURFACE,
	crate::VSCodeAPI::commands::executeCommand::SURFACE,
	crate::VSCodeAPI::commands::getCommands::SURFACE,
	crate::VSCodeAPI::debug::breakpoints::SURFACE,
	crate::VSCodeAPI::env::appHost::SURFACE,
	crate::VSCodeAPI::env::appName::SURFACE,
	crate::VSCodeAPI::env::appRoot::SURFACE,
	crate::VSCodeAPI::env::asExternalUri::SURFACE,
	crate::VSCodeAPI::env::isAppPortable::SURFACE,
	crate::VSCodeAPI::env::isNewAppInstall::SURFACE,
	crate::VSCodeAPI::env::language::SURFACE,
	crate::VSCodeAPI::env::logLevel::SURFACE,
	crate::VSCodeAPI::env::machineId::SURFACE,
	crate::VSCodeAPI::env::remoteName::SURFACE,
	crate::VSCodeAPI::env::sessionId::SURFACE,
	crate::VSCodeAPI::env::shell::SURFACE,
	crate::VSCodeAPI::env::uiKind::SURFACE,
	crate::VSCodeAPI::env::uriScheme::SURFACE,
	crate::VSCodeAPI::extensions::all::SURFACE,
	crate::VSCodeAPI::languages::setLanguageConfiguration::SURFACE,
	crate::VSCodeAPI::languages::setTextDocumentLanguage::SURFACE,
	crate::VSCodeAPI::scm::createSourceControl::SURFACE,
	crate::VSCodeAPI::tasks::taskExecutions::SURFACE,
	crate::VSCodeAPI::window::createOutputChannel::SURFACE,
	crate::VSCodeAPI::window::createTreeView::SURFACE,
	crate::VSCodeAPI::window::createWebviewPanel::SURFACE,
	crate::VSCodeAPI::window::showErrorMessage::SURFACE,
	crate::VSCodeAPI::window::showInformationMessage::SURFACE,
	crate::VSCodeAPI::window::showInputBox::SURFACE,
	crate::VSCodeAPI::window::showNotebookDocument::SURFACE,
	crate::VSCodeAPI::window::showOpenDialog::SURFACE,
	crate::VSCodeAPI::window::showQuickPick::SURFACE,
	crate::VSCodeAPI::window::showSaveDialog::SURFACE,
	crate::VSCodeAPI::window::showTextDocument::SURFACE,
	crate::VSCodeAPI::window::showWarningMessage::SURFACE,
	crate::VSCodeAPI::window::showWorkspaceFolderPick::SURFACE,
	crate::VSCodeAPI::window::withProgress::SURFACE,
	crate::VSCodeAPI::workspace::applyEdit::SURFACE,
	crate::VSCodeAPI::workspace::findFiles::SURFACE,
	crate::VSCodeAPI::workspace::getConfiguration::SURFACE,
	crate::VSCodeAPI::workspace::isTrusted::SURFACE,
	crate::VSCodeAPI::workspace::name::SURFACE,
	crate::VSCodeAPI::workspace::openTextDocument::SURFACE,
	crate::VSCodeAPI::workspace::rootPath::SURFACE,
	crate::VSCodeAPI::workspace::save::SURFACE,
	crate::VSCodeAPI::workspace::saveAll::SURFACE,
	crate::VSCodeAPI::workspace::updateWorkspaceFolders::SURFACE,
	crate::VSCodeAPI::workspace::workspaceFile::SURFACE,
	crate::VSCodeAPI::workspace::workspaceFolders::SURFACE,
];

/// Whether a manual tile serves `Surface`.
#[cfg(feature = "Water_Generated")]
pub fn Known(Surface:&str) -> bool { TILES.contains(&Surface) }

/// The borrowed `file:line` evidence rows for `Surface`.
#[cfg(feature = "Water_Generated")]
pub fn Evidence_Of(Surface:&str) -> &'static [&'static str] {
	if Surface
		== crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::SURFACE
	{
		return &crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::authentication::getAccounts::SURFACE {
		return &crate::VSCodeAPI::authentication::getAccounts::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::authentication::getSession::SURFACE {
		return &crate::VSCodeAPI::authentication::getSession::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::commands::executeCommand::SURFACE {
		return &crate::VSCodeAPI::commands::executeCommand::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::commands::getCommands::SURFACE {
		return &crate::VSCodeAPI::commands::getCommands::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::debug::breakpoints::SURFACE {
		return &crate::VSCodeAPI::debug::breakpoints::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::appHost::SURFACE {
		return &crate::VSCodeAPI::env::appHost::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::appName::SURFACE {
		return &crate::VSCodeAPI::env::appName::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::appRoot::SURFACE {
		return &crate::VSCodeAPI::env::appRoot::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::asExternalUri::SURFACE {
		return &crate::VSCodeAPI::env::asExternalUri::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::isAppPortable::SURFACE {
		return &crate::VSCodeAPI::env::isAppPortable::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::isNewAppInstall::SURFACE {
		return &crate::VSCodeAPI::env::isNewAppInstall::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::language::SURFACE {
		return &crate::VSCodeAPI::env::language::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::logLevel::SURFACE {
		return &crate::VSCodeAPI::env::logLevel::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::machineId::SURFACE {
		return &crate::VSCodeAPI::env::machineId::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::remoteName::SURFACE {
		return &crate::VSCodeAPI::env::remoteName::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::sessionId::SURFACE {
		return &crate::VSCodeAPI::env::sessionId::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::shell::SURFACE {
		return &crate::VSCodeAPI::env::shell::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::uiKind::SURFACE {
		return &crate::VSCodeAPI::env::uiKind::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::env::uriScheme::SURFACE {
		return &crate::VSCodeAPI::env::uriScheme::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::extensions::all::SURFACE {
		return &crate::VSCodeAPI::extensions::all::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::languages::setLanguageConfiguration::SURFACE
	{
		return &crate::VSCodeAPI::languages::setLanguageConfiguration::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::languages::setTextDocumentLanguage::SURFACE
	{
		return &crate::VSCodeAPI::languages::setTextDocumentLanguage::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::scm::createSourceControl::SURFACE {
		return &crate::VSCodeAPI::scm::createSourceControl::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::tasks::taskExecutions::SURFACE {
		return &crate::VSCodeAPI::tasks::taskExecutions::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::createOutputChannel::SURFACE {
		return &crate::VSCodeAPI::window::createOutputChannel::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::createTreeView::SURFACE {
		return &crate::VSCodeAPI::window::createTreeView::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::createWebviewPanel::SURFACE {
		return &crate::VSCodeAPI::window::createWebviewPanel::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showErrorMessage::SURFACE {
		return &crate::VSCodeAPI::window::showErrorMessage::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showInformationMessage::SURFACE {
		return &crate::VSCodeAPI::window::showInformationMessage::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showInputBox::SURFACE {
		return &crate::VSCodeAPI::window::showInputBox::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showNotebookDocument::SURFACE {
		return &crate::VSCodeAPI::window::showNotebookDocument::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showOpenDialog::SURFACE {
		return &crate::VSCodeAPI::window::showOpenDialog::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showQuickPick::SURFACE {
		return &crate::VSCodeAPI::window::showQuickPick::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showSaveDialog::SURFACE {
		return &crate::VSCodeAPI::window::showSaveDialog::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showTextDocument::SURFACE {
		return &crate::VSCodeAPI::window::showTextDocument::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showWarningMessage::SURFACE {
		return &crate::VSCodeAPI::window::showWarningMessage::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showWorkspaceFolderPick::SURFACE {
		return &crate::VSCodeAPI::window::showWorkspaceFolderPick::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::withProgress::SURFACE {
		return &crate::VSCodeAPI::window::withProgress::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::applyEdit::SURFACE {
		return &crate::VSCodeAPI::workspace::applyEdit::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::findFiles::SURFACE {
		return &crate::VSCodeAPI::workspace::findFiles::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::getConfiguration::SURFACE {
		return &crate::VSCodeAPI::workspace::getConfiguration::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::isTrusted::SURFACE {
		return &crate::VSCodeAPI::workspace::isTrusted::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::name::SURFACE {
		return &crate::VSCodeAPI::workspace::name::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::openTextDocument::SURFACE {
		return &crate::VSCodeAPI::workspace::openTextDocument::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::rootPath::SURFACE {
		return &crate::VSCodeAPI::workspace::rootPath::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::save::SURFACE {
		return &crate::VSCodeAPI::workspace::save::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::saveAll::SURFACE {
		return &crate::VSCodeAPI::workspace::saveAll::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::updateWorkspaceFolders::SURFACE {
		return &crate::VSCodeAPI::workspace::updateWorkspaceFolders::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::workspaceFile::SURFACE {
		return &crate::VSCodeAPI::workspace::workspaceFile::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::workspaceFolders::SURFACE {
		return &crate::VSCodeAPI::workspace::workspaceFolders::EVIDENCE;
	}

	&[]
}

/// The family tiles' borrowed evidence rows (`RPC::Family`, `Relay`).
#[cfg(feature = "Water_Generated")]
pub fn Family_Evidence() -> [&'static [&'static str]; 2] {
	[&crate::RPC::Family::EVIDENCE, &crate::Relay::EVIDENCE]
}

/// Checks every manual tile and family `EVIDENCE` row against the source tree.
#[cfg(feature = "Water_Generated")]
pub fn Evidence_Errors(MountainRoot:&std::path::Path) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Surface in TILES {
		Check_Rows(Surface, Evidence_Of(Surface), MountainRoot, &mut Out);
	}

	for (Index, Rows) in Family_Evidence().iter().enumerate() {
		Check_Rows(
			if Index == 0 { "RPC::Family" } else { "Relay" },
			Rows,
			MountainRoot,
			&mut Out,
		);
	}

	Out
}

/// Checks one evidence row set; appends one message per unresolvable row.
#[cfg(feature = "Water_Generated")]
fn Check_Rows(
	Label:&str,

	Rows:&[&'static str],

	MountainRoot:&std::path::Path,

	Out:&mut Vec<String>,
) {
	if Rows.is_empty() {
		Out.push(format!("{}: empty evidence", Label));

		return;
	}

	for Row in Rows {
		let mut Parts = Row.splitn(2, ':');

		let Path_Text = Parts.next().unwrap_or("");

		let Rest = Parts.next().unwrap_or("");

		let Line_Text:String =
			Rest.chars().take_while(|Item| Item.is_ascii_digit()).collect();

		if Path_Text.is_empty()
			|| !Path_Text.ends_with(".rs")
			|| Line_Text.is_empty()
		{
			Out.push(format!("{}: malformed evidence row: {}", Label, Row));

			continue;
		}

		let Path = MountainRoot.join(Path_Text);

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			Out.push(format!(
				"{}: missing evidence file: {}",
				Label, Path_Text
			));

			continue;
		};

		let Line:usize = Line_Text.parse().unwrap_or(0);

		let Count = Text.lines().count();

		if Line == 0 || Line > Count {
			Out.push(format!(
				"{}: evidence line {} out of range ({} lines): {}",
				Label, Line, Count, Path_Text
			));

			continue;
		}

		if Rest[Line_Text.len()..].trim().is_empty() {
			Out.push(format!(
				"{}: evidence row has no symbol description: {}",
				Label, Row
			));
		}
	}
}

/// Checks every manual tile's surface id against the `Path` scheme.
#[cfg(feature = "Water_Generated")]
pub fn Path_Errors(MountainRoot:&std::path::Path) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Surface in TILES {
		let Relative = crate::Path::SourceFile(Surface);

		if !MountainRoot.join(&Relative).is_file() {
			Out.push(format!(
				"{}: missing manual tile file: {}",
				Surface, Relative
			));

			continue;
		}

		match crate::Path::FromSource(&Relative) {
			Some(Round) if Round == Surface => {},

			_ => {
				Out.push(format!(
					"{}: {} does not round-trip through Path::FromSource",
					Surface, Relative
				))
			},
		}
	}

	Out
}

/// Dispatches `Surface` to its manual tile or the generic RPC family, or
/// `None` when neither serves it.
///
/// The layers are composed through `TileSet::First`: the manual `Tile::TILES`
/// layer first, then the `ExtHostRPC/` RPC family (rows in `Generated::RPC`
/// plus the prefix rule). Compiles in both feature sets: the manual tiles'
/// pure decision functions are unconditional; the RPC family branch exists
/// under `Water_Generated`.
pub fn Handle(Surface:&str, Args:&str) -> Option<Result<String, String>> {
	#[cfg(feature = "Water_Generated")]
	match crate::TileSet::First(Surface) {
		Some(crate::TileSet::Layer::Manual) => {
			return Manual_Handle(Surface, Args);
		},

		Some(crate::TileSet::Layer::RPC) => {
			return Some(crate::RPC::Family::Handle(Surface, Args));
		},

		_ => {},
	}

	#[cfg(not(feature = "Water_Generated"))]
	if let Some(Result) = Manual_Handle(Surface, Args) {
		return Some(Result);
	}

	None
}

/// The manual `Source` tile layer: each surface id maps to its pure decision
/// function. `Handle` reaches this layer through `TileSet::First` under
/// `Water_Generated` and directly without the generated tree.
fn Manual_Handle(Surface:&str, Args:&str) -> Option<Result<String, String>> {
	if Surface == crate::VSCodeAPI::authentication::getAccounts::SURFACE {
		return Some(crate::VSCodeAPI::authentication::getAccounts::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::authentication::getSession::SURFACE {
		return Some(crate::VSCodeAPI::authentication::getSession::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::commands::executeCommand::SURFACE {
		return Some(crate::VSCodeAPI::commands::executeCommand::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::commands::getCommands::SURFACE {
		return Some(crate::VSCodeAPI::commands::getCommands::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::debug::breakpoints::SURFACE {
		return Some(crate::VSCodeAPI::debug::breakpoints::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::appHost::SURFACE {
		return Some(crate::VSCodeAPI::env::appHost::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::appName::SURFACE {
		return Some(crate::VSCodeAPI::env::appName::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::appRoot::SURFACE {
		return Some(crate::VSCodeAPI::env::appRoot::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::asExternalUri::SURFACE {
		return Some(crate::VSCodeAPI::env::asExternalUri::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::isAppPortable::SURFACE {
		return Some(crate::VSCodeAPI::env::isAppPortable::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::isNewAppInstall::SURFACE {
		return Some(crate::VSCodeAPI::env::isNewAppInstall::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::language::SURFACE {
		return Some(crate::VSCodeAPI::env::language::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::logLevel::SURFACE {
		return Some(crate::VSCodeAPI::env::logLevel::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::machineId::SURFACE {
		return Some(crate::VSCodeAPI::env::machineId::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::remoteName::SURFACE {
		return Some(crate::VSCodeAPI::env::remoteName::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::sessionId::SURFACE {
		return Some(crate::VSCodeAPI::env::sessionId::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::shell::SURFACE {
		return Some(crate::VSCodeAPI::env::shell::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::uiKind::SURFACE {
		return Some(crate::VSCodeAPI::env::uiKind::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::env::uriScheme::SURFACE {
		return Some(crate::VSCodeAPI::env::uriScheme::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::extensions::all::SURFACE {
		return Some(crate::VSCodeAPI::extensions::all::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::languages::setLanguageConfiguration::SURFACE
	{
		return Some(
			crate::VSCodeAPI::languages::setLanguageConfiguration::Resolve(
				Args,
			),
		);
	}

	if Surface == crate::VSCodeAPI::languages::setTextDocumentLanguage::SURFACE
	{
		return Some(
			crate::VSCodeAPI::languages::setTextDocumentLanguage::Resolve(Args),
		);
	}

	if Surface == crate::VSCodeAPI::scm::createSourceControl::SURFACE {
		return Some(crate::VSCodeAPI::scm::createSourceControl::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::tasks::taskExecutions::SURFACE {
		return Some(crate::VSCodeAPI::tasks::taskExecutions::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::createOutputChannel::SURFACE {
		return Some(crate::VSCodeAPI::window::createOutputChannel::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::window::createTreeView::SURFACE {
		return Some(crate::VSCodeAPI::window::createTreeView::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::createWebviewPanel::SURFACE {
		return Some(crate::VSCodeAPI::window::createWebviewPanel::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::window::showErrorMessage::SURFACE {
		return Some(crate::VSCodeAPI::window::showErrorMessage::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::showInformationMessage::SURFACE {
		return Some(
			crate::VSCodeAPI::window::showInformationMessage::Resolve(Args),
		);
	}

	if Surface == crate::VSCodeAPI::window::showInputBox::SURFACE {
		return Some(crate::VSCodeAPI::window::showInputBox::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::showNotebookDocument::SURFACE {
		return Some(crate::VSCodeAPI::window::showNotebookDocument::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::window::showOpenDialog::SURFACE {
		return Some(crate::VSCodeAPI::window::showOpenDialog::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::showQuickPick::SURFACE {
		return Some(crate::VSCodeAPI::window::showQuickPick::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::showSaveDialog::SURFACE {
		return Some(crate::VSCodeAPI::window::showSaveDialog::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::showTextDocument::SURFACE {
		return Some(crate::VSCodeAPI::window::showTextDocument::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::showWarningMessage::SURFACE {
		return Some(crate::VSCodeAPI::window::showWarningMessage::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::window::showWorkspaceFolderPick::SURFACE {
		return Some(
			crate::VSCodeAPI::window::showWorkspaceFolderPick::Resolve(Args),
		);
	}

	if Surface == crate::VSCodeAPI::window::withProgress::SURFACE {
		return Some(crate::VSCodeAPI::window::withProgress::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::applyEdit::SURFACE {
		return Some(crate::VSCodeAPI::workspace::applyEdit::Relay(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::findFiles::SURFACE {
		return Some(crate::VSCodeAPI::workspace::findFiles::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::getConfiguration::SURFACE {
		return Some(crate::VSCodeAPI::workspace::getConfiguration::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::workspace::isTrusted::SURFACE {
		return Some(crate::VSCodeAPI::workspace::isTrusted::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::name::SURFACE {
		return Some(crate::VSCodeAPI::workspace::name::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::openTextDocument::SURFACE {
		return Some(crate::VSCodeAPI::workspace::openTextDocument::Relay(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::workspace::rootPath::SURFACE {
		return Some(crate::VSCodeAPI::workspace::rootPath::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::save::SURFACE {
		return Some(crate::VSCodeAPI::workspace::save::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::saveAll::SURFACE {
		return Some(crate::VSCodeAPI::workspace::saveAll::Relay(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::updateWorkspaceFolders::SURFACE {
		return Some(
			crate::VSCodeAPI::workspace::updateWorkspaceFolders::Resolve(Args),
		);
	}

	if Surface == crate::VSCodeAPI::workspace::workspaceFile::SURFACE {
		return Some(crate::VSCodeAPI::workspace::workspaceFile::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::workspace::workspaceFolders::SURFACE {
		return Some(crate::VSCodeAPI::workspace::workspaceFolders::Resolve(
			Args,
		));
	}

	#[cfg(feature = "Water_Generated")]
	{
		if Surface
			== crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::SURFACE
		{
			return Some(
				crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::Resolve(
					Args,
				),
			);
		}
	}

	None
}

/// The runtime call boundary used by the IPC/RPC handlers.
///
/// Under `Water_Generated` this is `ProviderLookup::Handle(Surface, Args)` (the
/// full registry precedence: manual tile -> `RPC::Family` -> Override ->
/// Generated `Native` replay -> `Relay` `Passthrough` fallback). Without the
/// generated tree it falls back to `Handle` (manual tiles) and `Relay::Relay`.
pub fn Dispatch(Surface:&str, Args:&str) -> Result<String, String> {
	#[cfg(feature = "Telemetry")]
	let DispatchStart = crate::Diagnostics::NowNano();

	let Outcome = {
		#[cfg(feature = "Water_Generated")]
		{
			crate::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
				Surface, Args,
			)
		}

		#[cfg(not(feature = "Water_Generated"))]
		{
			if let Some(Result) = Handle(Surface, Args) {
				Result
			} else {
				crate::Relay::Relay(Surface, Args)
			}
		}
	};

	crate::otel_span!(
		"mountain:tile:dispatch",
		DispatchStart,
		&[
			("tile.surface", Surface),
			("tile.outcome", if Outcome.is_ok() { "ok" } else { "err" }),
		]
	);

	Outcome
}
