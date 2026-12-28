//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve: two-phase resolve/release and inline-completion lifecycle dispatch
//!
//! ## Contract
//!
//! - `RecordAndAnnotate(<ProviderKind>, <Handle>, <Reply>) -> Value`: records
//!   the extHost cache id of a provide reply in
//!   `LanguageFeatureProvider::Lifecycle` (`ItemProvided`) and annotates the
//!   reply with `_providerHandle` so Sky can echo the handle on a later
//!   resolve/release call. Object replies get the field at the top level and on
//!   each element of their `items`/`completions`/`actions`/`hints`/`links`/
//!   `symbols`/`lenses`/`edits` arrays; array replies (paste/drop edits) get
//!   the field on each element.
//! - `Annotate(<Handle>, <Reply>) -> Value`: the same annotation without
//!   recording a session, used for resolved replies.
//! - `CompletionItemsRaw(<Environment>, <DocumentURI>, <Position>, <Context>,
//!   <Token>) -> Result<Option<Value>, Error_Common::Enum>`: forwards the raw
//!   `$provideCompletionItems` call with the same `[tagged URI, one-based
//!   position, context, token]` arguments as
//!   `ProviderLookup::Lookup::ProvideRawValue::Fn` across every matching
//!   completion provider in ascending handle order, skipping null and item-less
//!   replies, and returns the first reply with items (or the first non-null
//!   empty reply) recorded/annotated as above.
//! - `Fn(<Environment>, <ProviderKind>, <Method>, <Handle>, <IDArgs>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: validates that `<Handle>` is a
//!   registered provider of `<ProviderKind>`, moves the session `ItemProvided
//!   -> ResolveRequested`, forwards `[handle, IDArgs...]` to the exact extHost
//!   resolve method through `InvokeProviderMethod::Fn`, marks the session
//!   `Resolved` and returns the reply (`None` for `null`). An unknown handle or
//!   kind mismatch logs a warning and returns `Ok(None)`.
//! - `Release(<Environment>, <ProviderKind>, <Method>, <Handle>, <ID>) ->
//!   Value`: validates the registration, moves the session to `Released`, and
//!   sends `[handle, id]` to `$release*` on the `cocoon-main` sidecar as a
//!   notification. It always answers `Value::Null`; delivery errors are logged.
//! - `InlineLifecycle(<Method>, <Arguments>) -> Value`: sends
//!   `$handleInlineCompletion*` / `$freeInlineCompletionsList` to `cocoon-main`
//!   as a notification after validating the inline list for `(handle, pid)`;
//!   `$freeInlineCompletionsList` releases the list. It always answers
//!   `Value::Null`; delivery errors are logged.
//! - `MUST NOT` invent a resolve method name: the caller supplies the exact
//!   extHost method (`$resolveCompletionItem`, `$resolveCodeAction`,
//!   `$resolveInlayHint`, `$resolveDocumentLink`, `$resolveWorkspaceSymbol`,
//!   `$resolvePasteEdit`, `$resolveDropEdit`, `$resolveCodeLens`).
//! - `Fn` and `Release` reconcile the lifecycle against the live
//!   `LanguageProviders` map before validating the handle, so a provider
//!   registered/unregistered through an RPC boundary that bypasses
//!   `Registration::RegisterProvider` cannot leave stale sessions, provider
//!   entries or inline-completion lists behind.
//!
//! ## Limits
//!
//! - Does not validate the resolve reply beyond the null check; the sidecar
//!   JSON value is returned as-is (annotated with `_providerHandle`).
//! - Release and inline-lifecycle notifications are fire-and-forget: a dropped
//!   notification is logged, not retried.
//! - Under `ReactorProviders`, `$release*`, `$handleInlineCompletion*` and
//!   `$freeInlineCompletionsList` are classified as non-invocation lifecycle
//!   notifications (no reply, no registration lookup, no derived catalog
//!   invocation surface). They stay on `SendNotification` and are not forced
//!   through the request/reply provider proactor; the resolve callbacks that do
//!   expect a reply go through `InvokeProviderMethod` and are admitted by the
//!   proactor.
//! - Sessions are tracked only for the provider kinds in `Lifecycle::Kind`;
//!   signature-help releases forward without a recorded session; hierarchy
//!   sessions are recorded from the prepare replies' `_sessionId` (hover has no
//!   renderer dispose hook, so its release route is unused by Sky).
//!
//! ## Categories
//!
//! - `Callbacks` groups the resolve/release and inline-completion callbacks:
//!   `CocoonSideCar`, `SessionIDOfArgument`, `CompletionItemsRaw`, `Fn`,
//!   `Release`, `SendLifecycleNotification` and `InlineLifecycle`.
//! - `Annotation` groups the reply annotation helpers: `AnnotateElement`,
//!   `Annotate` and `RecordAndAnnotate`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Resolve::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Resolve/Callbacks.rs"]
pub mod Callbacks;

#[path = "Resolve/Annotation.rs"]
pub mod Annotation;

pub use Callbacks::*;

pub use Annotation::*;
