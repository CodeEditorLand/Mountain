//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface: UI methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for the `UserInterface.` prefix
//!   and the extension-facing message, quick-pick, input-box, dialog and
//!   progress method names (`showMessage`, `showInformationMessage`,
//!   `showWarningMessage`, `showErrorMessage`, `showQuickPick`, `showInputBox`,
//!   `showOpenDialog`, `showSaveDialog`, `withProgress`).
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `UserInterface.ShowMessage`, `ShowQuickPick`,
//!   `ShowInputBox`, `ShowOpenDialog` and `ShowSaveDialog`; returns `None`
//!   otherwise.
//! - Refuses `Window.*` methods by not claiming them: `Matches::Fn` checks only
//!   the `UserInterface.` prefix (mechanism: `starts_with`), so they reach
//!   `WindowUI`.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an unparseable dialog or quick-pick object by logging a warning
//!   and using the DTO default (mechanism: `match` on
//!   `serde_json::from_value`).
//! - `showMessage` (MainThreadMessageServiceShape.$showMessage) accepts both
//!   the Relay object shape `{ severity, message, options, commands }` and the
//!   positional `[severity, message, options, commands]` shape, normalizes the
//!   commands to `{ title }` action objects in `options.Actions` and returns
//!   the selected action's numeric handle/index (its `handle` field when
//!   present, otherwise its position in `commands`) or `null` when dismissed or
//!   unmatched. The ext host's `$showMessage` reply is `number | undefined` and
//!   indexes the original command list with it.
//! - `showInformationMessage` / `showWarningMessage` / `showErrorMessage`
//!   return the selected action title (the extension-facing API contract),
//!   while `showMessage` returns the numeric handle.
//!
//! ## Limits
//!
//! - Does not cover every method under the `UserInterface.` prefix; an unlisted
//!   method fails in the dispatcher.
//! - Drops quick-pick items that fail to deserialize instead of rejecting the
//!   request.
//! - Does not report deserialization fallbacks to the caller.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// User-interface method predicate.
#[path = "UserInterface/Matches.rs"]
pub mod Matches;

/// User-interface effect constructors.
#[path = "UserInterface/CreateEffect.rs"]
pub mod CreateEffect;

/// Value-to-DTO mapping helpers.
#[path = "UserInterface/Mapping.rs"]
pub mod Mapping;

/// Parameter readers for dialog and message payloads.
#[path = "UserInterface/Parameters.rs"]
pub mod Parameters;
