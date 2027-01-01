//! # LibraryMountain::Binary::Host::DebugREPL::Forms: structured control-plane forms
//!
//! ## Contract
//!
//! - `Fn(<Request>) -> String`: dispatches the structured forms `help`, `call`,
//!   `alert`, `alerts`, `last-alert`, `eval`, `ui`, `gates` / `features`,
//!   `availability` / `capabilities`, `app`, `window`, `workspace`, `dto`,
//!   `extensions`, `icons`, `config` / `configuration`, `commands` and
//!   `effects` / `effect-ledger`; an unknown form returns `refused: unknown
//!   form \`<form>\``.
//! - Every structured form answers `ok <compact JSON>` or `err <compact JSON>`
//!   (see `Reply`), never a panic.
//!
//! ## Limits
//!
//! - Legacy plain forms (`ping`, `state`, `where`, `log`, `watch`, `source`,
//!   `live`) are answered by `Answer` before this router runs.
//! - `ui`, `icons` and `commands` reach the live workbench through the `Eval`
//!   relay and answer `err {"kind":"unavailable"}` only when the page exposes
//!   no command service / no WebView window; see their leaves.

/// `help [form]` form catalog.
#[path = "Forms/Help.rs"]
pub mod Help;

/// `call <method> [params-json]` renderer IPC dispatch.
#[path = "Forms/Call.rs"]
pub mod Call;

/// `alert <message...>` native dialog trigger.
#[path = "Forms/Alert.rs"]
pub mod Alert;

/// `alerts` ledger listing.
#[path = "Forms/Alerts.rs"]
pub mod Alerts;

/// `last-alert` most recent alert record.
#[path = "Forms/LastAlert.rs"]
pub mod LastAlert;

/// `effects` / `effect-ledger` runtime effect ledger snapshot.
#[path = "Forms/EffectLedger.rs"]
pub mod EffectLedger;

/// `eval <js>` live WebView evaluation with a bounded result wait.
#[path = "Forms/Eval.rs"]
pub mod Eval;

/// `ui <command>` workbench command bridge via the live command service.
#[path = "Forms/UI.rs"]
pub mod UI;

/// `gates` / `features` compiled features and runtime flags.
#[path = "Forms/Gates.rs"]
pub mod Gates;

/// `availability` / `capabilities` runtime feature availability, fallbacks and
/// warnings.
#[path = "Forms/FeatureAvailability.rs"]
pub mod FeatureAvailability;

/// `app`, `window`, `workspace`, `dto`, `extensions`, `icons`, `config`,
/// `commands` JSON snapshots.
#[path = "Forms/Snapshot.rs"]
pub mod Snapshot;

/// Dispatches one structured form.
pub fn Fn(Request:&Request::DebugREPLRequestRow) -> String {

	match Request.Form.as_str() {
		"help" => Help::Fn(Request),

		"call" => Call::Fn(Request),

		"alert" => Alert::Fn(Request),

		"alerts" => Alerts::Fn(),

		"last-alert" => LastAlert::Fn(),

		"effects" | "effect-ledger" => EffectLedger::Fn(),

		"eval" => Eval::Fn(Request),

		"ui" => UI::Fn(Request),

		"gates" | "features" => Gates::Fn(),

		"availability" | "capabilities" => FeatureAvailability::Fn(),

		"app" => Snapshot::App::Fn(),

		"window" => Snapshot::Window::Fn(),

		"workspace" => Snapshot::Workspace::Fn(),

		"dto" => Snapshot::DTO::Fn(),

		"extensions" => Snapshot::Extensions::Fn(),

		"icons" => Snapshot::Icons::Fn(),

		"config" | "configuration" => Snapshot::Configuration::Fn(),

		"commands" => Snapshot::Commands::Fn(Request),

		Other => Reply::Refused(format!("unknown form `{Other}`")),
	}
}

use super::{Reply, Request};
