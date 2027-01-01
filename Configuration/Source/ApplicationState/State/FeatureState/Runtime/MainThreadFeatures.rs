//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures: in-memory MainThread feature registries
//!
//! ## Contract
//!
//! - `Registry` (default build): mutex-guarded `BBTreeMap<String, Value>` with
//!   `Insert`, `Get`, `Remove`, `Contains`, `Keys`, `Values`, `Len`, `IsEmpty`,
//!   `Update`, `UpdateEntry`, `Merge`, `Append`, `AppendField`, `SetField`,
//!   `Increment`, `Clear` and `Take` operations; every read clones the stored
//!   value so no lock is held across an effect `.await`. Under
//!   `ReactorMainThread` every family's `Registry` is the actor-owned handle
//!   described below.
//! - `IDCounter` (default build): relaxed atomic counter with `Next` and
//!   `Peek`. Under `ReactorMainThread` every family's counter is the
//!   actor-owned handle with sync `Peek` and async `Next`.
//! - `State`: aggregates the MainThread feature registries into six groups -
//!   `Testing`, `Notebooks`, `Chat`, `LanguageModels`, `Editors` and `Services`
//!   - so the `MainThread*` effect families keep real state instead of
//!   returning typed defaults.
//! - `ServiceState.URIOpeners` is the unified external-URI-opener registry
//!   keyed by opener id (multiple openers per scheme; entries carry `kind:
//!   "externalUriOpener"`, `schemes`, `extensionId`, `label`, `options`,
//!   `priority` and `state: "Registered"`). `ServiceState.URIOpenAttempts`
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
//! - Kernel lifecycle (add/update/remove, source actions, variables and
//!   executions) is stock-renderer-owned (`MainThreadNotebookKernels`); the
//!   Mountain `Notebooks.Kernels`/`KernelSourceActions`/`Executions` state is
//!   written only by `NotebookProvider` registrations and the live
//!   `sky:notebook:*` helpers, and no refused `MainThreadNotebooks` arm
//!   evicts kernels.
//! - Closed notebook documents are evicted by
//!   `MainThreadNotebooks::Kernel::CloseNotebook::Fn` (Sky's
//!   `sky:notebook:closed` IPC arm), which removes the document, its editors
//!   and its executions. `NotebookProvider::OnDidCloseNotebookDocument` remains
//!   bookkeeping only.

//! ## Reactor mode (`ReactorMainThread`)
//!
//! - The reusable per-registry reactor lives in `Core::Reactor`: one typed
//!   actor per registry (or ID counter) owns its map/counter and publishes
//!   immutable `Latest<Arc<Snapshot>>` values; handles borrow snapshots with no
//!   mutex for reads and send typed commands for writes.
//! - Converted families: all six groups use the reactor handles under
//!   `ReactorMainThread` - `Editors` (Tabs, Groups, Insets, DecorationTypes,
//!   TextEditors, DiffInformation, NextTabID, NextInsetID, NextGroupID),
//!   `Testing` (Controllers, Items, Runs, Profiles, RunConfigs, Outputs,
//!   Coverage, Messages, Diffs, Retired, DiffSubscribers, NextRunID), `Chat`
//!   (all 28 registries), `LanguageModels` (all 16 registries), `Notebooks`
//!   (all registries plus NextEditorID, NextDocumentID and NextMessagingID) and
//!   `Services` (all registries plus their counters).
//! - Callers in async contexts use `MainThreadWrite!` / `MainThreadNext!` to
//!   await the original-named reactor writers under `ReactorMainThread` while
//!   keeping the default synchronous call unchanged. Synchronous boundaries
//!   that ignore write results use `MainThreadWriteSync!`, which selects the
//!   documented fire-and-forget `*Detached` bridge under the feature.
//! - `Core::SharedRegistry` / `Core::SharedIDCounter` remain available as
//!   explicit opt-in aliases for the unchanged mutex registry and atomic
//!   counter (`Legacy`) when a caller deliberately stays synchronous; no
//!   MainThread family uses them by default under `ReactorMainThread`.

pub mod Core;

pub mod Features;

pub mod Testing;

/// Feature-aware MainThread registry write for converted async callers.
///
/// - Default: expands to the synchronous registry call
///   `$Registry.$Method($($Arguments)*)`.
/// - `ReactorMainThread`: expands to the same call with `.await`, awaiting the
///   owning actor's reply after the new snapshot has been published. The call
///   must be inside an async context under the feature.
#[macro_export]
macro_rules! MainThreadWrite {

	($Registry:expr, $Method:ident ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.$Method($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.$Method($($Arguments)*).await
		}
	}};
}

/// Feature-aware MainThread registry write for synchronous boundaries.
///
/// - Default: expands to the synchronous registry call.
/// - `ReactorMainThread`: expands to the matching `*Detached` bridge method,
///   which enqueues the same typed command without waiting. Detached writes
///   cannot report replaced values, `bool`/`u64` results or read-your-writes;
///   use `MainThreadWrite!` from async callers whenever a result matters.
#[macro_export]
macro_rules! MainThreadWriteSync {

	($Registry:expr, Insert ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Insert($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.InsertDetached($($Arguments)*)
		}
	}};

	($Registry:expr, Remove ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Remove($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.RemoveDetached($($Arguments)*)
		}
	}};

	($Registry:expr, Take ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Take($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.TakeDetached($($Arguments)*)
		}
	}};

	($Registry:expr, Update ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Update($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.UpdateDetached($($Arguments)*)
		}
	}};

	($Registry:expr, UpdateEntry ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.UpdateEntry($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.UpdateEntryDetached($($Arguments)*)
		}
	}};

	($Registry:expr, Merge ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Merge($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.MergeDetached($($Arguments)*)
		}
	}};

	($Registry:expr, Append ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Append($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.AppendDetached($($Arguments)*)
		}
	}};

	($Registry:expr, AppendField ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.AppendField($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.AppendFieldDetached($($Arguments)*)
		}
	}};

	($Registry:expr, SetField ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.SetField($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.SetFieldDetached($($Arguments)*)
		}
	}};

	($Registry:expr, Increment ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Increment($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.IncrementDetached($($Arguments)*)
		}
	}};

	($Registry:expr, Clear ( $($Arguments:tt)* )) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Registry.Clear($($Arguments)*)
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Registry.ClearDetached($($Arguments)*)
		}
	}};
}

/// Feature-aware MainThread ID counter mint for converted async callers.
///
/// - Default: expands to `$Counter.Next()`.
/// - `ReactorMainThread`: expands to `$Counter.Next().await`, returning the
///   value held before the increment. Must be inside an async context under the
///   feature.
#[macro_export]
macro_rules! MainThreadNext {

	($Counter:expr) => {{
		#[cfg(not(feature = "ReactorMainThread"))]
		{
			$Counter.Next()
		}

		#[cfg(feature = "ReactorMainThread")]
		{
			$Counter.Next().await
		}
	}};
}

use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use parking_lot::Mutex;

use serde_json::{Value, json};
