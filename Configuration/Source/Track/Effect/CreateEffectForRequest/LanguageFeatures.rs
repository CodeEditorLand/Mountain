//! # CreateEffectForRequest::LanguageFeatures: provider registration and invocation
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true when `MethodName` starts with
//!   `register_` and ends with `_provider` (the legacy notification
//!   registration wires).
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: resolves a registration wire from `Registration::Const` and
//!   builds the registration effect.
//! - `CreateSupportEffect::Fn<R:Runtime>(&str, Value) ->
//!   Option<Result<MappedEffect, String>>`: handles the MainThread
//!   language-feature methods that the `MainThread` domain delegates here:
//!   `unregister`, the `emit*` events, the file-data resolvers and the
//!   `provide*`/`prepare*` provider calls (including `provideNewSymbolNames`
//!   and `provideStructuralDiff`).
//! - `MainThreadRegistration::Fn` / `CreateMainThreadRegistration::Fn`: the
//!   camelCase MainThread registration wires (`registerHoverProvider`,
//!   `registerCompletionsProvider`, ...) map through `MainRegistration::Const`
//!   to the same registration effect; they are claimed by the `MainThread`
//!   domain, not by `Matches::Fn`.
//! - `Registration::Const` MUST be the single declaration mapping the
//!   snake-case notification wire names to `ProviderType::Enum`; `Lower::Track`
//!   derives `Track::Projection` from it. `MainRegistration::Const` is the
//!   parallel table for the camelCase MainThread wires.
//! - `MainRegistration::Const` MUST map `registerNavigateTypeSupport` to
//!   `ProviderType::Enum::WorkspaceSymbol`: that is the extHost
//!   `registerWorkspaceSymbolProvider` wire (the workbench handler registers a
//!   workspace-symbol provider), so `$provideWorkspaceSymbols` and
//!   `$resolveWorkspaceSymbol` can find the registration by kind.
//! - Registration MUST store the provider under the extension-host handle
//!   (`ApplicationState.Extension.ProviderRegistration`) with sidecar
//!   `"cocoon-main"`, so the reverse `$provide*` call carries the handle Cocoon
//!   knows. It accepts both the object shape (`handle`, `language_selector`,
//!   `extension_id`, `options`) and the positional MainThread shape (`[handle,
//!   selector, ...]`).
//! - Registration and `unregister` MUST mirror the provider in the resolve
//!   lifecycle (`Lifecycle::ProviderRegistered`/`ProviderUnregistered`) so the
//!   resolve-capable `provide*` arms can record item sessions and
//!   `$resolve*`/`$release*` callbacks can validate the handle.
//! - `provide*`/`prepare*` MUST resolve the document URI and position from
//!   either shape and forward to the matching
//!   `LanguageFeature::Registry::Trait` call (or, for `NewSymbolNames` and
//!   `StructuralDiff`, the inherent `MountainEnvironment` helper), returning
//!   the provider's JSON result (`null` when no provider answers). Position
//!   input may be zero-based `{line, character}`/`_line`/`_character` or
//!   one-based `{lineNumber, column}`; the effect always builds a zero-based
//!   `Position::Struct` and the feature methods convert it to the one-based
//!   extHost wire position before forwarding.
//! - Hover, completion, location and formatting providers (`provideHover`,
//!   `provideCompletionItems`, `provideDefinition`, `provideTypeDefinition`,
//!   `provideImplementation`, `provideDeclaration`, `provideReferences`,
//!   `provideDocumentFormattingEdits`, `provideDocumentRangeFormattingEdits`,
//!   `provideDocumentRangesFormattingEdits`, `provideOnTypeFormattingEdits`)
//!   MUST forward raw sidecar replies through
//!   `ProviderLookup::Lookup::ProvideRawValue::Fn` (or
//!   `Forward::Request_Method::Fn` for `provideDocumentRangesFormattingEdits`,
//!   whose provider kind maps to the single-range method): the extHost returns
//!   the compressed suggest DTO, `$mid` URI `LocationLink`/location shapes,
//!   TextEdit DTOs keyed `text` and verbose-hover fields (not the typed Common
//!   DTOs).
//! - `provideCompletionItems` MUST use `Resolve::CompletionItemsRaw::Fn` rather
//!   than `ProvideRawValue` so the raw `$provideCompletionItems` reply has its
//!   `x` cache id recorded and is annotated with `_providerHandle` for
//!   `$resolveCompletionItem`/`$releaseCompletionItems`.
//! - `provideDocumentRangesFormattingEdits`, `provideColorPresentations`,
//!   `provideMultiDocumentHighlights`, `provideDocumentOnDropEdits`,
//!   `prepareDocumentPaste` and `providePasteEdits` resolve the URI and
//!   positional arguments and delegate to the matching `Registry::Trait`
//!   method; the drop/paste arms accept the optional leading numeric
//!   `requestId` argument before the resource.
//! - `provideDocumentSemanticTokens`/`provideSemanticTokensFull` MUST forward
//!   the wire's optional `previousResultId` (numeric or string) as a string
//!   through `ProvideSemanticTokensFullWithPrevious`; the extHost expects the
//!   numeric adapter id, which Cocoon coerces.
//!   `provideDocumentRangeSemanticTokens` forwards only the range because the
//!   compiled extHost range method takes no previous result id.
//! - Hierarchy traversal MUST preserve the provider `handle`, `sessionId`,
//!   `itemId` and optional `uri` from either `[handle, sessionId, itemId,
//!   token]`, `[handle, item]` or a named object into the item DTO so the
//!   feature method can resolve the registration by handle and send `[handle,
//!   sessionId, itemId]` (mechanism: `Support::Shapes::HierarchyItemOf::Fn`).
//! - `provide*`/`prepare*` MUST bind the wire's cancellation token (the last
//!   positional argument, or the named `token`/`cancellationToken`/`requestId`
//!   field) as `MountainEnvironment::WithRequestIdentifier` around the effect
//!   so `InvokeProvider` registers it for `language:cancelRequest`.
//! - `provideNewSymbolNames` MUST ask the ext host whether the provider
//!   supports the automatic trigger kind through
//!   `MainThread::Families::MainThreadServices::SendSupportsAutomaticNewSymbolNamesTriggerKind::Fn`
//!   (`ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`) and
//!   store the answer in
//!   `MainThread.Services.NewSymbolNamesTriggerSupport[<handle>]` before
//!   forwarding the provider call; a failed probe does not fail the provide.
//!   `emitInlineCompletionsChange` MUST push the current inline-completions
//!   unification state (`{ codeUnification, modelUnification,
//!   extensionUnification, expAssignments }`, with `extensionUnification` read
//!   from `chat.extensionUnification.enabled`) through
//!   `MainThread::Families::MainThreadServices::SendInlineCompletionsUnificationState::Fn`
//!   (`ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState`).
//! - `unregister` MUST remove the provider registered under the handle.
//! - Refuses a wire with no row and no handler with `None` (mechanism: `?` on
//!   `Support::ProviderOf::Fn` and the fall-through arm).
//!
//! ## Limits
//!
//! - Does not validate duplicate wires here; the build-time derivation owns
//!   that check.
//! - `provideNewSymbolNames` and `provideStructuralDiff` dispatch through
//!   `MountainEnvironment`'s inherent helpers because `Registry::Trait` does
//!   not declare those two provider kinds.
//! - The raw `provideHover` arm forwards the ext-host `HoverContext`
//!   (`includeDeclaration`, `verbosity`) as the fourth provider argument,
//!   defaulting to `{}` when the wire omits it. The typed
//!   `Registry::ProvideHover` path (gRPC `ProvideHoverRequest`) has no context
//!   parameter. The typed gRPC `ProvideSemanticTokensFull` path also has no
//!   previous-result-id field (the JSON IPC and MainThread effect paths use the
//!   inherent `ProvideSemanticTokensFullWithPrevious` helper instead).
//! - The `emit*` events have no Mountain backend and return `null`.
//! - The `resolvePasteFileData`/`resolveDocumentOnDropFileData` arms answer
//!   from `DataTransfer`'s per-request cache (`{ "buffer": <base64> }`); the
//!   bytes are only present while the originating provide forward is in flight
//!   and only when the renderer embedded them, so a missing request or data id
//!   fails explicitly instead of returning empty content.
//!
//! ## Layout
//!
//! - `Matches` and `CreateEffect` are the dispatcher leaf paths; `Registration`
//!   and `MainRegistration` own the wire tables; `MainThreadRegistration`,
//!   `CreateMainThreadRegistration` and `CreateSupportEffect` own the
//!   MainThread-delegated wires.
//! - Shared helpers live under the `Support` category router:
//!   `Support::ProviderOf::Fn`, `Support::CreateProviderEffect::Fn`,
//!   `Support::Params::*` and `Support::Shapes::*`. This router holds no
//!   definitions of its own.

#[path = "LanguageFeatures/Matches.rs"]
pub mod Matches;

#[path = "LanguageFeatures/CreateEffect.rs"]
pub mod CreateEffect;

#[path = "LanguageFeatures/Registration.rs"]
pub mod Registration;

#[path = "LanguageFeatures/MainRegistration.rs"]
pub mod MainRegistration;

#[path = "LanguageFeatures/MainThreadRegistration.rs"]
pub mod MainThreadRegistration;

#[path = "LanguageFeatures/CreateMainThreadRegistration.rs"]
pub mod CreateMainThreadRegistration;

#[path = "LanguageFeatures/CreateSupportEffect.rs"]
pub mod CreateSupportEffect;

#[path = "LanguageFeatures/Support.rs"]
pub mod Support;
