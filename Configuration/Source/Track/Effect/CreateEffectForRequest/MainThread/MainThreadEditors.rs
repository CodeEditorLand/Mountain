//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors: stateful editor, tab and inset family
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for the MainThread text-editor methods
//!   (`registerTextEditorDecorationType`, `removeTextEditorDecorationType`,
//!   `trySetDecorations`, `trySetDecorationsFast`, `tryRevealRange`,
//!   `tryApplyEdits`, `tryInsertSnippet`, `tryHideEditor`, `trySetOptions`,
//!   `trySetSelections`, `tryShowEditor`, `getDiffInformation`), the editor
//!   tab/group methods (`closeTab`, `closeGroup`, `moveTab`) and the editor
//!   inset methods (`createEditorInset`, `disposeEditorInset`, the
//!   `MainThreadEditorInsetsShape.*` notifications).
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `TryInsertSnippet::Fn(&Arc<ApplicationRunTime>, &Value) -> Result<Value,
//!   String>` implements `tryInsertSnippet(id, versionId, snippet, ranges,
//!   options)`: it expands the snippet text to plain text
//!   (`Snippet::ExpandSnippet::Fn`) and emits one
//!   `sky://editor/apply-text-edits` per call: one edit per supplied range,
//!   with the editor id resolved to a URI through
//!   `Arguments::ResolveEditorURI::Fn`. It records the last snippet on the
//!   editor entry and returns whether the emit succeeded. State machine:
//!   SnippetRequested -> Expanded -> EditsEmitted (or EmitFailed); ranges
//!   absent fall back to the editor's stored selections.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Editors`
//!   (tabs, groups, insets, decoration types, text-editor records, diff
//!   information) and update the notebook editor selections in
//!   `ApplicationState.Feature.MainThread.Notebooks.Editors` when the id is a
//!   notebook editor.
//! - `MUST` resolve the editor id to a URI through the notebook/text editor
//!   registries before emitting `sky://decoration/set-ranges`,
//!   `sky://editor/revealRange` and `sky://editor/apply-text-edits`; when the
//!   id is not a known editor but already looks like a URI it is used as-is.
//!   `tryApplyEdits` falls back to `sky://editor/applyEdits` when no URI can be
//!   resolved.
//! - `MUST` answer awaited calls with typed values: `closeTab`/`closeGroup`
//!   return whether any tracked tab/group was handled, `tryApplyEdits` returns
//!   the emit result, `MainThreadEditorInsetsShape.postMessage` returns whether
//!   the inset exists, `getDiffInformation` returns the stored diff array (or
//!   `[]`), and every other notification returns `null`.
//! - `closeTab(tabIds, preserveFocus?)` removes each known tab from
//!   `Editors.Tabs` and its group's `tabs`, reindexes the remaining tabs in
//!   that group, moves the group's `activeTab` when the removed tab was active,
//!   sends `$acceptTabOperation` close (`{ kind: 1, groupId, index, tabDto }`)
//!   to Cocoon so the ext host drops the tab and fires `onDidChangeTabs`, and
//!   emits `sky://editor/tab-close` (`{ preserveFocus, tabIds, tabs: [{ id,
//!   groupId, index, uri }] }`) so Sky closes the live workbench tabs through
//!   `IEditorGroupsService` (`group.closeEditors([editor], { preserveFocus })`,
//!   falling back to `IEditorService.closeEditors`). State machine: `TabClosed`
//!   (mirror) -> `Notified` (`$acceptTabOperation` close); the next Sky
//!   snapshot either agrees with the mirror or re-opens the tab when the close
//!   was vetoed or Sky could not close it. Returns true when at least one tab
//!   was removed from the mirror.
//! - `closeGroup(groupIds, preserveFocus?)` removes every tab of each known
//!   group from `Editors.Tabs` (highest index first, so each emitted close
//!   index still addresses the tab present in the ext-host model), sends one
//!   `$acceptTabOperation` close per tab, clears the group's `tabs` and
//!   `activeTab`, and emits `sky://editor/tab-group-close` (`{ preserveFocus,
//!   groupIds, groups: [{ id, index }] }`) so Sky closes all editors in the
//!   group (`group.closeAllEditors()`, then `EditorGroups.removeGroup(group)`
//!   when the group is empty). The group record stays in the mirror until Sky's
//!   next snapshot reports the workbench group removal (the structural
//!   `$acceptTabsChanged` resync) or the surviving last empty group. State
//!   machine: `TabClosed` -> `GroupClosed` -> `Notified`. Returns true when at
//!   least one requested group was tracked or a tab was removed.
//! - Refuses an empty editor id by dropping the update (mechanism: `if`
//!   guards).
//! - Editor insets: `createEditorInset(handle, id, uri, line, height, options,
//!   extensionId, extensionLocation)` stores the inset in
//!   `ApplicationState.Feature.MainThread.Editors.Insets` and emits
//!   `sky://editor/inset-created`; `disposeEditorInset(handle)` removes it and
//!   emits `sky://editor/inset-disposed` only when an entry was removed. The
//!   `MainThreadEditorInsetsShape.postMessage`/`setHtml`/`setOptions`
//!   notifications update the stored inset and emit
//!   `sky://editor/inset-message`, `sky://editor/inset-set-html` and
//!   `sky://editor/inset-set-options`; a `postMessage` for an unknown handle is
//!   not emitted and returns `false`. State machine: `Created ->
//!   Html/OptionsUpdated -> MessagePosted -> Disposed`.
//!
//! ## Limits
//!
//! - Tab and group records are populated from the authoritative Sky workbench
//!   tab/group snapshot (`sky:editor:tabsChanged`, diffed in `DispatchMatch`
//!   into `$acceptTabOperation` / `$acceptTabGroupUpdate`). Tab ids are the
//!   stable Sky ids (`<groupId>~<editorId>-<typeId>-<resource>`); a snapshot
//!   prunes groups/tabs that disappeared.
//! - Extension-initiated `closeTab`/`closeGroup` drive the workbench only
//!   through Sky's `sky://editor/tab-close` / `sky://editor/tab-group-close`
//!   handler and the exposed `IEditorGroupsService`/`IEditorService`; without
//!   Sky (or when the workbench vetoes a dirty close) the next snapshot
//!   re-opens the tab/group in the mirror. The effect returns before Sky
//!   finishes closing, so the ext-host `tabGroups.close()` result reflects the
//!   mirror update, not a workbench veto. `closeGroup` leaves the group record
//!   for the snapshot to prune and never removes the last root group (the
//!   workbench keeps it). `moveTab` only updates the mirror.
//! - Snippet expansion is textual, not a snippet session: tabstop placeholders
//!   are replaced by their default text, choices by their first option, and
//!   transformations by empty text. Known variables (date/time, random, UUID,
//!   `TM_FILENAME`, `TM_FILENAME_BASE`, `TM_DIRECTORY`, `TM_FILEPATH`,
//!   `RELATIVE_FILEPATH`, `WORKSPACE_NAME`) expand; unknown braced variables
//!   expand to empty text, unknown bare `$NAME` stays literal. Selection and
//!   clipboard variables (`TM_SELECTED_TEXT`, `CLIPBOARD`, `TM_CURRENT_LINE`,
//!   `TM_CURRENT_WORD`) and language comment variables expand to empty text
//!   because the request carries no selection/clipboard or language context.
//!   There is no tabstop navigation or final-cursor placement. The ext host
//!   still sees `true` when Sky accepted the edit.
//! - Insets are stored and emitted here; Sky's bridge paints the view zone and
//!   inset webview when `__CEL_SERVICES__.WebviewService` (the workbench
//!   `IWebviewService`) and a matching code editor are exposed, and otherwise
//!   keeps the state mirror plus `cel:editor:inset-*` DOM events. Mountain
//!   itself never creates an iframe or view zone, and the
//!   `ExtHostEditorInsets$onDidReceiveMessage`/`$onDidDispose` relays stay
//!   owned by Sky. The `sky://webview/*` fallback arms in `MainThread.rs` are
//!   unreachable for the `MainThreadEditorInsetsShape.*` names because this
//!   module claims them.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Method-name predicate for the editor, tab and inset family.
#[path = "MainThreadEditors/Matches.rs"]
pub mod Matches;

/// Effect constructor for the editor, tab and inset family.
#[path = "MainThreadEditors/CreateEffect.rs"]
pub mod CreateEffect;

/// Snippet insertion (`tryInsertSnippet`) effect.
#[path = "MainThreadEditors/TryInsertSnippet.rs"]
pub mod TryInsertSnippet;

/// Document context used by snippet variables.
#[path = "MainThreadEditors/SnippetContext.rs"]
pub mod SnippetContext;

/// Argument, editor-id and URI helpers.
#[path = "MainThreadEditors/Arguments.rs"]
pub mod Arguments;

/// Snippet text expansion and range helpers.
#[path = "MainThreadEditors/Snippet.rs"]
pub mod Snippet;
