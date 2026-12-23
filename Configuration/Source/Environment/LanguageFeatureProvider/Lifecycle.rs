//! # LibraryMountain::Environment::LanguageFeatureProvider::Lifecycle: resolve/release and inline-completion lifecycle state
//!
//! ## Contract
//!
//! - Tracks the language-feature provider lifecycle `ProviderRegistered ->
//!   ItemProvided -> ResolveRequested -> Resolved -> Released` in a
//!   process-local registry keyed by `(handle, kind, sessionId)`.
//! - `ProviderRegistered(<handle>, <kind>)` records a provider registration and
//!   clears any stale sessions for that handle;
//!   `ProviderUnregistered(<handle>)` removes the provider and every session
//!   and inline-completion list owned by it.
//! - `Reconcile(<IsRegistered>)` removes every provider, session and
//!   inline-completion list whose handle is no longer present in the live
//!   `LanguageProviders` map. `ProviderLookup::ReconcileLifecycle` supplies the
//!   membership test, and `EnsureProvider` self-heals handles that reached the
//!   provider map through an RPC boundary (gRPC `RegisterProvider`,
//!   generic-notification dispatch, MainThread registration effects) instead of
//!   `Registration::RegisterProvider`.
//! - `RecordItem(<handle>, <kind>, <reply>)` extracts the extHost cache id from
//!   a provide reply (`x`, `cacheId`, `pid` or the first `_cacheId[0]` of an
//!   edit array; hierarchy arrays fall back to each item's `_sessionId`),
//!   records each session in the `ItemProvided` phase and returns the number of
//!   sessions recorded.
//! - `ResolveRequested(<handle>, <kind>, <sessionId>)` returns `false` when the
//!   provider handle is not registered or its kind differs; otherwise it moves
//!   the session to `ResolveRequested` (recording an out-of-order session with
//!   a warning when the caller skipped `ItemProvided`).
//! - `Resolved(<handle>, <kind>, <sessionId>)` moves the session to `Resolved`;
//!   `Released(<handle>, <kind>, <sessionId>)` moves it to `Released` and
//!   removes it.
//! - Inline-completion lists are tracked by `(handle, pid)` with the
//!   originating request id: `RecordInlineList`, `InlineListAlive`,
//!   `ReleaseInlineList` and `InlineRequestOf` let the caller validate
//!   `$handleInlineCompletion*` and `$freeInlineCompletionsList` callbacks and
//!   correlate the list with the `language:cancelRequest` id.
//! - `MUST` never hold the registry lock across an await: every function is
//!   synchronous and returns owned values.
//!
//! ## Limits
//!
//! - Process-local only: state is not persisted and is lost on restart.
//! - The registry is a `LazyLock<Mutex<...>>` static rather than
//!   `ApplicationState` state because the lifecycle is private to
//!   `LanguageFeatureProvider`.
//! - No time-based eviction: a session lives until it is released, its provider
//!   is unregistered, or `Reconcile` observes the handle missing from the live
//!   provider map (the next provider lookup, resolve/release or Sky
//!   language-feature IPC request runs that reconciliation), so a caller that
//!   never releases keeps its entry only while the provider stays registered.

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;

/// One phase of the provider/session state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
	/// The provider handle was registered.
	ProviderRegistered,

	/// A provide reply carried a cache id and the session was recorded.
	ItemProvided,

	/// A resolve callback was requested for the session.
	ResolveRequested,

	/// The resolve callback returned.
	Resolved,

	/// The release callback ran and the session was removed.
	Released,
}

/// The lifecycle-relevant provider kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
	/// Completion item provider (`$resolveCompletionItem`).
	Completion,

	/// Code action provider (`$resolveCodeAction`).
	CodeAction,

	/// Inlay hint provider (`$resolveInlayHint`).
	InlayHint,

	/// Document link provider (`$resolveDocumentLink`).
	DocumentLink,

	/// Workspace symbol provider (`$resolveWorkspaceSymbol`).
	WorkspaceSymbol,

	/// Document paste edit provider (`$resolvePasteEdit`).
	DocumentPasteEdit,

	/// Document drop edit provider (`$resolveDropEdit`).
	DocumentDropEdit,

	/// Code lens provider (`$resolveCodeLens`).
	CodeLens,

	/// Inline completion provider (`$handleInlineCompletion*`).
	InlineCompletion,

	/// Hover provider (`$releaseHover`).
	Hover,

	/// Signature help provider (`$releaseSignatureHelp`).
	SignatureHelp,

	/// Semantic tokens provider (`$releaseDocumentSemanticTokens`).
	SemanticTokens,

	/// Call hierarchy provider (`$releaseCallHierarchy`).
	CallHierarchy,

	/// Type hierarchy provider (`$releaseTypeHierarchy`).
	TypeHierarchy,
}

impl Kind {
	/// Maps a provider type to its lifecycle kind, or `None` when the provider
	/// kind has no resolve/release lifecycle tracked here.
	pub(crate) fn FromProvider(
		ProviderKind:ProviderType::Enum,
	) -> Option<Self> {
		Some(match ProviderKind {
			ProviderType::Enum::Completion => Kind::Completion,
			ProviderType::Enum::CodeAction => Kind::CodeAction,
			ProviderType::Enum::InlayHint => Kind::InlayHint,
			ProviderType::Enum::DocumentLink => Kind::DocumentLink,
			ProviderType::Enum::WorkspaceSymbol => Kind::WorkspaceSymbol,
			ProviderType::Enum::DocumentPasteEdit => Kind::DocumentPasteEdit,
			ProviderType::Enum::DocumentDropEdit => Kind::DocumentDropEdit,
			ProviderType::Enum::CodeLens => Kind::CodeLens,
			ProviderType::Enum::InlineCompletion => Kind::InlineCompletion,
			ProviderType::Enum::Hover => Kind::Hover,
			ProviderType::Enum::SignatureHelp => Kind::SignatureHelp,
			ProviderType::Enum::SemanticTokens
			| ProviderType::Enum::DocumentRangeSemanticTokens => Kind::SemanticTokens,
			ProviderType::Enum::CallHierarchy => Kind::CallHierarchy,
			ProviderType::Enum::TypeHierarchy => Kind::TypeHierarchy,
			_ => return None,
		})
	}
}

/// One item/session entry.
#[derive(Clone, Debug)]
struct Session {
	/// Current phase.
	Phase:Phase,

	/// Number of items recorded for the session.
	ItemCount:u32,
}

/// One registered provider entry.
#[derive(Clone, Debug)]
struct Provider {
	/// Provider kind.
	Kind:Kind,

	/// Current provider phase.
	Phase:Phase,

	/// Number of live sessions owned by the provider.
	SessionCount:u32,
}

/// One inline-completion list entry.
#[derive(Clone, Debug)]
struct InlineList {
	/// Request id that produced the list, when the caller supplied one.
	RequestId:Option<String>,

	/// Current phase.
	Phase:Phase,
}

/// The process-local lifecycle registry.
#[derive(Default)]
struct Registry {
	/// Registered providers by handle.
	Providers:BTreeMap<u32, Provider>,

	/// Sessions by `(handle, kind, sessionId)`.
	Sessions:BTreeMap<(u32, Kind, u64), Session>,

	/// Inline-completion lists by `(handle, pid)`.
	InlineLists:BTreeMap<(u32, u64), InlineList>,
}

/// The single process-local lifecycle registry.
static LifecycleRegistry:LazyLock<Mutex<Registry>> =
	LazyLock::new(|| Mutex::new(Registry::default()));

/// Reads the first element of an id array (`[sessionId, itemId]`) or a bare
/// numeric id.
pub(crate) fn SessionIdOf(Value:&Value) -> Option<u64> {
	match Value {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => Text.parse::<u64>().ok(),

		Value::Array(Items) => Items.first().and_then(SessionIdOf),

		_ => None,
	}
}

/// Extracts the session id carried by a provide reply.
fn ReplySessionIdOf(Kind:Kind, Reply:&Value) -> Option<u64> {
	match Reply {
		Value::Object(Object) => {
			let Candidate = match Kind {
				Kind::InlineCompletion => {
					Object
						.get("pid")
						.or_else(|| Object.get("x"))
						.or_else(|| Object.get("cacheId"))
				},

				Kind::Completion => {
					Object
						.get("x")
						.or_else(|| Object.get("cacheId"))
						.or_else(|| Object.get("pid"))
				},

				_ => {
					Object
						.get("cacheId")
						.or_else(|| Object.get("pid"))
						.or_else(|| Object.get("x"))
						.or_else(|| Object.get("id"))
				},
			};

			Candidate.and_then(SessionIdOf)
		},

		Value::Array(Items) => {
			Items.iter().find_map(|Item| {
				Item.get("_cacheId")
					.and_then(SessionIdOf)
					.or_else(|| Item.get("cacheId").and_then(SessionIdOf))
			})
		},

		_ => None,
	}
}

/// Records a provider registration and clears stale sessions for the handle.
pub(crate) fn ProviderRegistered(Handle:u32, Kind:Kind) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.Sessions.retain(|(SessionHandle, ..), _| *SessionHandle != Handle);

	Registry.InlineLists.retain(|(ListHandle, _), _| *ListHandle != Handle);

	Registry.Providers.insert(
		Handle,
		Provider { Kind, Phase:Phase::ProviderRegistered, SessionCount:0 },
	);
}

/// Removes a provider and every session and inline list it owns.
pub(crate) fn ProviderUnregistered(Handle:u32) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.Providers.remove(&Handle);

	Registry.Sessions.retain(|(SessionHandle, ..), _| *SessionHandle != Handle);

	Registry.InlineLists.retain(|(ListHandle, _), _| *ListHandle != Handle);
}

/// Removes every provider, session and inline list whose handle is no longer
/// present in the live provider registration map.
pub(crate) fn Reconcile(IsRegistered:impl Fn(u32) -> bool) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.Providers.retain(|Handle, _| IsRegistered(*Handle));

	Registry.Sessions.retain(|(Handle, ..), _| IsRegistered(*Handle));

	Registry.InlineLists.retain(|(Handle, _), _| IsRegistered(*Handle));
}

/// Ensures a provider entry exists without clearing sessions.
pub(crate) fn EnsureProvider(Handle:u32, Kind:Kind) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	// A handle reused for a different provider kind (an RPC-boundary
	// re-registration) replaces the stale entry and its sessions/lists.
	let KindChanged = Registry
		.Providers
		.get(&Handle)
		.is_some_and(|Provider| Provider.Kind != Kind);

	if KindChanged {
		Registry
			.Sessions
			.retain(|(SessionHandle, ..), _| *SessionHandle != Handle);

		Registry.InlineLists.retain(|(ListHandle, _), _| *ListHandle != Handle);

		Registry.Providers.remove(&Handle);
	}

	Registry.Providers.entry(Handle).or_insert(Provider {
		Kind,
		Phase:Phase::ProviderRegistered,
		SessionCount:0,
	});
}

/// Records one or more `ItemProvided` sessions from a provide reply and returns
/// the number of sessions recorded.
pub(crate) fn RecordItem(Handle:u32, Kind:Kind, Reply:&Value) -> u32 {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if !Registry.Providers.contains_key(&Handle) {
		dev_log!(
			"language",
			"warn: [Lifecycle] recording item for unregistered provider handle {}",
			Handle
		);

		Registry.Providers.insert(
			Handle,
			Provider { Kind, Phase:Phase::ProviderRegistered, SessionCount:0 },
		);
	}

	let mut Recorded = 0u32;

	match Reply {
		Value::Array(Items) => {
			for Item in Items {
				let Some(SessionId) = Item
					.get("_cacheId")
					.and_then(SessionIdOf)
					.or_else(|| Item.get("cacheId").and_then(SessionIdOf))
					.or_else(|| {
						match Kind {
							Kind::CallHierarchy | Kind::TypeHierarchy => {
								Item.get("_sessionId").and_then(SessionIdOf)
							},

							_ => None,
						}
					})
				else {
					continue;
				};

				let Session = Registry
					.Sessions
					.entry((Handle, Kind, SessionId))
					.or_insert(Session {
						ItemCount:0,
						Phase:Phase::ItemProvided,
					});

				Session.Phase = Phase::ItemProvided;

				Session.ItemCount = Session.ItemCount.saturating_add(1);

				Recorded = Recorded.saturating_add(1);
			}
		},

		_ => {
			if let Some(SessionId) = ReplySessionIdOf(Kind, Reply) {
				let Session = Registry
					.Sessions
					.entry((Handle, Kind, SessionId))
					.or_insert(Session {
						ItemCount:0,
						Phase:Phase::ItemProvided,
					});

				Session.Phase = Phase::ItemProvided;

				Session.ItemCount = Session.ItemCount.saturating_add(1);

				Recorded = 1;
			}
		},
	}

	if Recorded > 0 {
		if let Some(Provider) = Registry.Providers.get_mut(&Handle) {
			Provider.SessionCount =
				Provider.SessionCount.saturating_add(Recorded);
		}
	}

	Recorded
}

/// Moves a session to `ResolveRequested`; returns `false` only when the
/// provider handle is not registered or its kind differs.
pub(crate) fn ResolveRequested(
	Handle:u32,

	Kind:Kind,

	SessionId:Option<u64>,
) -> bool {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Some(Provider) = Registry.Providers.get(&Handle) else {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested for unregistered provider handle {}",
			Handle
		);

		return false;
	};

	if Provider.Kind != Kind {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested with kind {:?} for provider handle {} registered as {:?}",
			Kind,
			Handle,
			Provider.Kind
		);

		return false;
	}

	let Some(SessionId) = SessionId else {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested without a session id for provider handle {}",
			Handle
		);

		return true;
	};

	let Session = Registry
		.Sessions
		.entry((Handle, Kind, SessionId))
		.or_insert(Session { ItemCount:0, Phase:Phase::ResolveRequested });

	if Session.Phase == Phase::ItemProvided || Session.Phase == Phase::Resolved
	{
		Session.Phase = Phase::ResolveRequested;
	} else if Session.Phase != Phase::ResolveRequested {
		dev_log!(
			"language",
			"warn: [Lifecycle] resolve requested from unexpected phase {:?} for handle {} session {}",
			Session.Phase,
			Handle,
			SessionId
		);

		Session.Phase = Phase::ResolveRequested;
	}

	true
}

/// Marks a session `Resolved`.
pub(crate) fn Resolved(Handle:u32, Kind:Kind, SessionId:Option<u64>) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Some(SessionId) = SessionId else {
		return;
	};

	if let Some(Session) = Registry.Sessions.get_mut(&(Handle, Kind, SessionId))
	{
		Session.Phase = Phase::Resolved;
	}
}

/// Marks a session `Released` and removes it.
pub(crate) fn Released(Handle:u32, Kind:Kind, SessionId:Option<u64>) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Some(SessionId) = SessionId else {
		return;
	};

	if let Some(mut Session) =
		Registry.Sessions.remove(&(Handle, Kind, SessionId))
	{
		Session.Phase = Phase::Released;
	}
}

/// Records an inline-completion list under `(handle, pid)` with the request id
/// that produced it.
pub(crate) fn RecordInlineList(Handle:u32, Pid:u64, RequestId:Option<String>) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if !Registry.Providers.contains_key(&Handle) {
		Registry.Providers.insert(
			Handle,
			Provider {
				Kind:Kind::InlineCompletion,
				Phase:Phase::ProviderRegistered,
				SessionCount:0,
			},
		);
	}

	Registry.InlineLists.insert(
		(Handle, Pid),
		InlineList { Phase:Phase::ItemProvided, RequestId },
	);
}

/// Returns whether an inline-completion list is still alive.
pub(crate) fn InlineListAlive(Handle:u32, Pid:u64) -> bool {
	let Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.InlineLists.contains_key(&(Handle, Pid))
}

/// Returns the request id recorded for an inline-completion list.
pub(crate) fn InlineRequestOf(Handle:u32, Pid:u64) -> Option<String> {
	let Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry
		.InlineLists
		.get(&(Handle, Pid))
		.and_then(|List| List.RequestId.clone())
}

/// Marks an inline-completion list `Released` and removes it together with its
/// session entry.
pub(crate) fn ReleaseInlineList(Handle:u32, Pid:u64) {
	let mut Registry = LifecycleRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if let Some(mut List) = Registry.InlineLists.remove(&(Handle, Pid)) {
		List.Phase = Phase::Released;
	}

	Registry.Sessions.remove(&(Handle, Kind::InlineCompletion, Pid));
}
