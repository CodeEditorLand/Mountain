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
//! - `Handle(Surface, Args) -> Option<Result<String, String>>`: returns
//!   `Some(tile decision)` when `Surface` has a manual tile,
//!   `Some(RPC::Family::Handle(Surface, Args))` for any `ExtHostRPC/...`
//!   surface under `Water_Generated`, and `None` otherwise, so dispatch
//!   precedence is manual -> RPC family -> Override -> Generated -> Relay
//!   (Passthrough fallback, applied by `ProviderLookup::Handle`).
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
//!   generated tree); `Handle` and `Dispatch` compile in both feature sets.
//! - The `VSCodeAPI` tiles added here are declared with `#[path]` under
//!   `Configuration/Source/VSCodeAPI/` so their file layout still matches
//!   `Path::SourceFile(Surface)`; `TILES`, `Known`, `Evidence_Of` and `Handle`
//!   cover every declared tile.
//! - Pure decision only: the caller performs the transport side effects.
//! - `Evidence_Errors` checks the file and line range, not the semantic truth
//!   of the description text.

/// `VSCodeAPI/commands/getCommands` tile.
#[path = "VSCodeAPI/commands/getCommands.rs"]
pub mod getCommands;

/// `VSCodeAPI/window/showErrorMessage` tile.
#[path = "VSCodeAPI/window/showErrorMessage.rs"]
pub mod showErrorMessage;

/// `VSCodeAPI/window/showWarningMessage` tile.
#[path = "VSCodeAPI/window/showWarningMessage.rs"]
pub mod showWarningMessage;

/// `VSCodeAPI/workspace/applyEdit` tile.
#[path = "VSCodeAPI/workspace/applyEdit.rs"]
pub mod applyEdit;

/// `VSCodeAPI/workspace/saveAll` tile.
#[path = "VSCodeAPI/workspace/saveAll.rs"]
pub mod saveAll;

/// Every manual tile surface id, sorted.
#[cfg(feature = "Water_Generated")]
pub const TILES:[&str; 10] = [
	crate::ExtHostRPC::MainThreadCommandsShape::executeCommand::SURFACE,

	crate::VSCodeAPI::commands::executeCommand::SURFACE,

	self::getCommands::SURFACE,

	self::showErrorMessage::SURFACE,

	crate::VSCodeAPI::window::showInformationMessage::SURFACE,

	self::showWarningMessage::SURFACE,

	self::applyEdit::SURFACE,

	crate::VSCodeAPI::workspace::getConfiguration::SURFACE,

	crate::VSCodeAPI::workspace::openTextDocument::SURFACE,

	self::saveAll::SURFACE,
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

	if Surface == crate::VSCodeAPI::commands::executeCommand::SURFACE {
		return &crate::VSCodeAPI::commands::executeCommand::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::window::showInformationMessage::SURFACE {
		return &crate::VSCodeAPI::window::showInformationMessage::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::getConfiguration::SURFACE {
		return &crate::VSCodeAPI::workspace::getConfiguration::EVIDENCE;
	}

	if Surface == crate::VSCodeAPI::workspace::openTextDocument::SURFACE {
		return &crate::VSCodeAPI::workspace::openTextDocument::EVIDENCE;
	}

	if Surface == self::getCommands::SURFACE {
		return &self::getCommands::EVIDENCE;
	}

	if Surface == self::showErrorMessage::SURFACE {
		return &self::showErrorMessage::EVIDENCE;
	}

	if Surface == self::showWarningMessage::SURFACE {
		return &self::showWarningMessage::EVIDENCE;
	}

	if Surface == self::applyEdit::SURFACE {
		return &self::applyEdit::EVIDENCE;
	}

	if Surface == self::saveAll::SURFACE {
		return &self::saveAll::EVIDENCE;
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
/// Compiles in both feature sets: the manual tiles' pure decision functions are
/// unconditional; the `RPC::Family` branch exists under `Water_Generated`.
pub fn Handle(Surface:&str, Args:&str) -> Option<Result<String, String>> {

	if Surface == crate::VSCodeAPI::commands::executeCommand::SURFACE {
		return Some(crate::VSCodeAPI::commands::executeCommand::Resolve(Args));
	}

	if Surface == crate::VSCodeAPI::window::showInformationMessage::SURFACE {
		return Some(
			crate::VSCodeAPI::window::showInformationMessage::Resolve(Args),
		);
	}

	if Surface == crate::VSCodeAPI::workspace::getConfiguration::SURFACE {
		return Some(crate::VSCodeAPI::workspace::getConfiguration::Resolve(
			Args,
		));
	}

	if Surface == crate::VSCodeAPI::workspace::openTextDocument::SURFACE {
		return Some(crate::VSCodeAPI::workspace::openTextDocument::Relay(
			Args,
		));
	}

	if Surface == self::getCommands::SURFACE {
		return Some(self::getCommands::Resolve(Args));
	}

	if Surface == self::showErrorMessage::SURFACE {
		return Some(self::showErrorMessage::Resolve(Args));
	}

	if Surface == self::showWarningMessage::SURFACE {
		return Some(self::showWarningMessage::Resolve(Args));
	}

	if Surface == self::applyEdit::SURFACE {
		return Some(self::applyEdit::Relay(Args));
	}

	if Surface == self::saveAll::SURFACE {
		return Some(self::saveAll::Relay(Args));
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

		if Surface.starts_with(crate::RPC::Family::PREFIX) {
			return Some(crate::RPC::Family::Handle(Surface, Args));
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
