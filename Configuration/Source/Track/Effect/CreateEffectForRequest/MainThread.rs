//! # CreateEffectForRequest::MainThread: MainThread* shape fallbacks
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for every method the generated
//!   `EffectClaims` table claims for `MainThread`: the MainThread shape methods
//!   Relay forwards as bare camelCase wire names that no dedicated domain owns
//!   (chat, notebook, testing, language-model, GitHub, power, tunnel,
//!   text-editor, bulk-edit, progress and provider-registration families), plus
//!   the `MainThreadLanguageFeaturesShape` camelCase registrations and support
//!   methods that the `LanguageFeatures` domain cannot claim without widening
//!   its `register_*_provider` predicate.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for every claimed method, or returns `None`
//!   when the method is not handled.
//! - MUST answer awaited calls with a typed result rather than an unknown
//!   method error: every method claimed for `MainThread` is owned by one of the
//!   stateful family modules or by the remaining fallback arms in
//!   `CreateEffect` (GitHub returns its typed error result, URI helpers echo
//!   their argument, `releaseClient` acknowledges with `null`).
//! - MUST route where a real backend exists: workspace edits go through
//!   `sky://workspace/applyEdit`, progress through the progress Sky-emits,
//!   `registerTextEditorProvider` through the Webview domain, `download`
//!   through HTTP. Language-feature support methods delegate to
//!   `LanguageFeatures::CreateSupportEffect::Fn`; StockRenderer-owned
//!   camelCase language registrations are relayed only to the stock renderer.
//! - MUST consult the stateful family modules before the fallback match, in
//!   this order: `Families::MainThreadTesting`,
//!   `Families::MainThreadNotebooks`, `Families::MainThreadChat`,
//!   `Families::MainThreadLanguageModels`, `Families::MainThreadEditors` and
//!   `Families::MainThreadServices`. Those modules keep registries in
//!   `ApplicationState.Feature.MainThread` (testing controllers/items/runs,
//!   notebook documents/editors/kernels/executions, chat agents/sessions/
//!   context, language-model providers/tools/requests, editor tabs/insets/
//!   decorations, and power/tunnel/MCP/speech/timeline/localization/logger/
//!   socket/comment/automation providers), fan lifecycle events out to the
//!   existing `sky://tests/*` channels, and resolve URIs through those
//!   registries before emitting editor channels. The power family
//!   (`Families::MainThreadServices`) additionally polls the OS power state and
//!   pushes `ExtHostPower$onDidChangeOnBatteryPower`,
//!   `$onDidChangeThermalState`, `$onDidLockScreen`, `$onDidUnlockScreen`,
//!   `$onDidSuspend` and `$onDidResume` to the extension host.
//! - Refuses a method outside the claimed set with `None` (mechanism: `match`
//!   fall-through).
//! - Declares only its children: `Matches`, `CreateEffect`, `URIText`, `URIAt`,
//!   `Utilities` and the `Families` category router; this file holds no
//!   definition of its own.
//!
//! ## Limits
//!
//! - Methods owned by the family modules are handled only there; the fallback
//!   match no longer carries duplicate arms for chat, notebook, testing,
//!   language-model, editor/tab/inset, comment or service methods.
//! - GitHub integration has no Mountain backend: the fallback returns the typed
//!   error result every `GitHubResultDTO` caller handles.
//! - Shared handle/argument/clock/reverse-request helpers live in `Utilities`;
//!   the fallback's URI reader lives in `URIText`/`URIAt` because `download`
//!   accepts both a bare string and a `URIComponents` object.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// MainThread method predicate.
pub mod Matches;

/// MainThread fallback effect constructor.
pub mod CreateEffect;

/// URI-shaped value reader.
pub mod URIText;

/// Positional URI argument reader.
pub mod URIAt;

/// Shared MainThread family helpers (handle keys, argument reads, clock,
/// reverse requests).
pub mod Utilities;

/// Category router for the stateful MainThread family modules.
pub mod Families;
