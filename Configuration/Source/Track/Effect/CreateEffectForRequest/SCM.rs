//! # CreateEffectForRequest::SCM: the source-control methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `vscode.diff`, `$scm:openDiff`,
//!   `git.openChange`, `git.openFile` and any name starting with `$scm:`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for the legacy provider methods
//!   (`$scm:createSourceControl`, `$scm:updateSourceControl`,
//!   `$scm:updateGroup`, `$scm:registerInputBox`), the main-thread SCM methods
//!   (`$scm:registerSourceControl`, `$scm:unregisterSourceControl`,
//!   `$scm:registerGroups`, `$scm:updateGroupLabel`, `$scm:unregisterGroup`,
//!   `$scm:spliceResourceStates`, `$scm:setInputBox*`,
//!   `$scm:setValidationProviderIsEnabled`, `$scm:showValidationMessage`,
//!   `$scm:onDidChangeHistoryProvider*`, `$scm:onDidChangeArtifacts`), the
//!   workbench callback methods (`$scm:onInputBoxValueChange`,
//!   `$scm:setSelectedSourceControl`, `$scm:executeResourceCommand`), the
//!   quick-diff methods (`$scm:registerQuickDiffProvider`,
//!   `$scm:unregisterQuickDiffProvider`,
//!   `$scm:createSourceControlDiffInformation`,
//!   `$scm:disposeSourceControlDiffInformation`) and the diff aliases
//!   `vscode.diff`, `$scm:openDiff`, `git.openChange` and `git.openFile`.
//! - `Params::{HandleParamOf, StringParamOf, OptionalHandleParamOf,
//!   BoolParamOf}::Fn` read named or positional parameters;
//!   `Transport::{SkyRequest, Command}::Fn` send the SCM UI requests and
//!   `URI::RootURIString::Fn` rebuilds a root URI string.
//! - The main-thread methods round-trip through `sky://scm/register`,
//!   `sky://scm/unregister` or `sky://scm/command` via
//!   `SendUserInterfaceRequest`; the diff aliases MUST forward the parameters
//!   to `sky://editor/diff` and return `null` when the request fails.
//! - Provider-scoped `sky://scm/command` payloads (`registerGroups`,
//!   `spliceResourceStates`, `updateGroup`, `updateGroupLabel`,
//!   `unregisterGroup`, `updateSourceControl` and the input-box setters) are
//!   retained per provider handle in `Replay` so `sky:replay-events` can
//!   re-emit the exact live sequence after a renderer reload;
//!   `registerSourceControl` and `unregisterSourceControl` clear the provider's
//!   retained log. With the opt-in `ReactorScmReplay` Cargo feature that log is
//!   owned by `Replay::Actor::SCMReplayActor` (typed commands/events,
//!   per-provider generations with stale rejection, bounded provider table and
//!   outcome ledger, `Shutdown`); without it the legacy `Lazy<Mutex<..>>` log
//!   is unchanged. `unregisterSourceControl` clears only the generation it
//!   observed (`Replay::ForgetIfCurrent`) so a late unregister cannot wipe a
//!   newer registration that reused the handle.
//! - `$scm:setInputBoxValue` / `$scm:setInputBoxPlaceholder` also persist the
//!   value/placeholder on the Mountain provider through `StoreInputBoxValue` /
//!   `StoreInputBoxPlaceholder` before forwarding to Sky, so
//!   `GetSourceControls` reflects extension writes without emitting
//!   `SCMProviderChanged` (which would reset Sky's SCM input model).
//! - `$scm:setInputBoxEnablement` / `$scm:setInputBoxVisibility` also persist
//!   the `Enabled` / `Visible` flags on the Mountain provider through
//!   `StoreInputBoxEnablement` / `StoreInputBoxVisibility` before forwarding to
//!   Sky's `sky://scm/command` (`setInputBoxEnablement` /
//!   `setInputBoxVisibility`), with the same no-`SCMProviderChanged` rule.
//! - `$scm:onInputBoxValueChange` calls
//!   `SourceControlManagementProvider::OnInputBoxValueChange::Fn` (state
//!   machine `InputBoxIdle -> ValueChanged -> Notified`);
//!   `$scm:setSelectedSourceControl` calls `SetSelectedSourceControl`
//!   (`SelectedProvider -> Selected -> Notified`);
//!   `$scm:executeResourceCommand` calls `ExecuteResourceCommand` (`Requested
//!   -> Dispatched -> Replied`). Payloads accept named object fields (`handle`,
//!   `value`, `groupHandle`, `resourceHandle`, `preserveFocus`) and positional
//!   arrays.
//! - Refuses any other method with `Matches::Fn == false` and `CreateEffect::Fn
//!   == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Other `$scm:*` names match `Matches::Fn` but have no `CreateEffect::Fn`
//!   arm and return `None`.
//! - `$scm:updateSourceControl` persists
//!   count/commitTemplate/acceptInputCommand through the provider trait but the
//!   remaining `SCMProviderFeatures` (contextValue, actionButton,
//!   statusBarCommands, quick-diff/history/artifact flags) only travel to Sky;
//!   they are not retained for replay.
//! - Quick-diff, history-provider and artifact-provider data callbacks to the
//!   extension host (`$provideOriginalResource`, `$provideHistoryItems`,
//!   `$provideArtifacts`, `$validateInput`) are not invoked from here; Sky's
//!   SCM shim calls them through Cocoon's `cocoon:request` reverse routes
//!   (`scm.provideOriginalResource`, `scm.provideHistoryItems`,
//!   `scm.provideArtifacts`, `scm.validateInput`).
//! - The workbench callback arms do not validate provider/group/resource
//!   handles before dispatching: the ext host answers `undefined` for an
//!   unknown source control or group, and the helpers log unknown providers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// SCM method predicate.
#[path = "SCM/Matches.rs"]
pub mod Matches;

/// SCM effect constructors.
#[path = "SCM/CreateEffect.rs"]
pub mod CreateEffect;

/// SCM parameter readers.
#[path = "SCM/Params.rs"]
pub mod Params;

/// SCM Sky transport helpers.
#[path = "SCM/Transport.rs"]
pub mod Transport;

/// SCM URI helpers.
#[path = "SCM/URI.rs"]
pub mod URI;

/// Retained SCM UI commands for boot-time replay.
#[path = "SCM/Replay.rs"]
pub mod Replay;
