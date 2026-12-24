//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures: in-memory MainThread feature registries
//!
//! ## Contract
//!
//! - `Registry`: mutex-guarded `BTreeMap<String, Value>` with `Insert`, `Get`,
//!   `Remove`, `Contains`, `Keys`, `Values`, `Len`, `IsEmpty`, `Update`,
//!   `UpdateEntry`, `Merge`, `Append`, `AppendField`, `SetField`, `Increment`,
//!   `Clear` and `Take` operations; every read clones the stored value so no
//!   lock is held across an effect `.await`.
//! - `IdCounter`: relaxed atomic counter with `Next` and `Peek`.
//! - `State`: aggregates the MainThread feature registries into six groups -
//!   `Testing`, `Notebooks`, `Chat`, `LanguageModels`, `Editors` and `Services`
//!   - so the `MainThread*` effect families keep real state instead of
//!   returning typed defaults.
//! - `ServiceState.UriOpeners` is the unified external-URI-opener registry
//!   keyed by opener id (multiple openers per scheme; entries carry `kind:
//!   "externalUriOpener"`, `schemes`, `extensionId`, `label`, `options`,
//!   `priority` and `state: "Registered"`). `ServiceState.UriOpenAttempts`
//!   holds the latest open attempt per URI (`CandidateListed ->
//!   CanOpenEvaluated -> Opened` / `OpenFailed`).
//! - `MUST` start every id counter at 1 in `Default`.
//! - Refuses an unknown key: `Get`/`Remove`/`Update` return `None`/`false`
//!   (mechanism: `Option`/`bool`).
//!
//! ## Limits
//!
//! - State is process-local and in-memory; nothing here is persisted across
//!   restarts.
//! - Values are opaque JSON. The effect families own the field vocabulary and
//!   validate shapes; the registry never inspects entries.
//! - Completed test runs are pruned to the most recent `MaxFinishedRuns`
//!   entries by `TestingState::RetainFinishedRuns` (their outputs, coverage and
//!   messages are removed with them); callers invoke it after a run reaches a
//!   terminal status.
//! - Disposed kernels are removed together with their messages and source
//!   actions by `MainThreadNotebooks::CreateEffect::Fn`, which also drops cell and
//!   notebook executions whose `controllerId` matches the removed kernel.
//! - Closed notebook documents are evicted by
//!   `MainThreadNotebooks::Kernel::CloseNotebook::Fn` (Sky's `sky:notebook:closed` IPC
//!   arm), which removes the document, its editors and its executions.
//!   `NotebookProvider::OnDidCloseNotebookDocument` remains bookkeeping only.

pub mod Core;
pub mod Features;
pub mod Testing;

use std::collections::BTreeMap;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use serde_json::Value;
use serde_json::json;
