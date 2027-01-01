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
//!   Option<Result<MappedEffect, String>>`: handles the MainThread Split
//!   language-feature methods that the `MainThread` domain delegates here: the
//!   file-data resolvers and the `provide*`/`prepare*` provider calls
//!   (including `provideNewSymbolNames` and `provideStructuralDiff`).
//!   StockRenderer-owned `$unregister` and `$emit*` notifications are relayed
//!   only to the stock renderer and have no Mountain arm.
//! - The camelCase MainThread registration wires (`registerHoverProvider`,
//!   `registerCompletionsProvider`, ...) are StockRenderer-owned void methods:
//!   Cocoon relays them only to the stock renderer `MainThreadLanguageFeatures`
//!   and no longer forwards them to Mountain, so the former
//!   `MainThreadRegistration`/`CreateMainThreadRegistration` lookup and effect
//!   are deleted.
//! - `Registration::Const` re-exports the generated legacy snake-case
//!   notification wire table (`Maintain Codegen LanguageFeatureSurface` emits
//!   it from upstream VS Code facts and the owned legacy wire policy);
//!   `Lower::Track` reads the same generated table and derives
//!   `Track::Projection` from it. `Registration::Provider` also derives
//!   non-language provider kinds by snake-casing the canonical generated
//!   `SurfaceDescriptor` Provider rows. The camelCase MainThread wires are
//!   StockRenderer-owned generated facts (`SurfaceDescriptor`
//!   MainThreadProtocol rows); the language reactor provider catalog derives
//!   them and their provider kinds from those generated rows plus the generated
//!   registration table, so no parallel hand wire table exists here.
//! - Registration MUST store the provider under the extension-host handle
//!   (`ApplicationState.Extension.ProviderRegistration`) with sidecar
//!   `"cocoon-main"`, so the reverse `$provide*` call carries the handle Cocoon
//!   knows. It accepts both the object shape (`handle`, `language_selector`,
//!   `extension_id`, `options`) and the positional MainThread shape (`[handle,
//!   selector, ...]`).
//! - Registration MUST mirror the provider in the resolve lifecycle
//!   (`Lifecycle::ProviderRegistered`) so the resolve-capable `provide*` arms
//!   can record item sessions and `$resolve*`/`$release*` callbacks can
//!   validate the handle.
//! - `provide*`/`prepare*` MUST resolve the document URI and position from
//!   either shape and forward to the matching
//!   `LanguageFeature::Registry::ContractRegistryTrait` call (or, for
//!   `NewSymbolNames` and `StructuralDiff`, the inherent `MountainEnvironment`
//!   helper), returning the provider's JSON result (`null` when no provider
//!   answers). Position input may be zero-based `{line,
//!   character}`/`_line`/`_character` or one-based `{lineNumber, column}`; the
//!   effect always builds a zero-based `Position::DTOPosition` and the feature
//!   methods convert it to the one-based extHost wire position before
//!   forwarding.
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
//!   positional arguments and delegate to the matching
//!   `Registry::ContractRegistryTrait` method; the drop/paste arms accept the
//!   optional leading numeric `requestId` argument before the resource.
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
//! - Refuses a wire with no row and no handler with `None` (mechanism: `?` on
//!   `Support::ProviderOf::Fn` and the fall-through arm).
//!
//! ## Limits
//!
//! - Does not validate duplicate wires here; the build-time derivation owns
//!   that check.
//! - `provideNewSymbolNames` and `provideStructuralDiff` dispatch through
//!   `MountainEnvironment`'s inherent helpers because
//!   `Registry::ContractRegistryTrait` does not declare those two provider
//!   kinds.
//! - The raw `provideHover` arm forwards the ext-host `HoverContext`
//!   (`includeDeclaration`, `verbosity`) as the fourth provider argument,
//!   defaulting to `{}` when the wire omits it. The typed
//!   `Registry::ProvideHover` path (gRPC `ProvideHoverRequest`) has no context
//!   parameter. The typed gRPC `ProvideSemanticTokensFull` path also has no
//!   previous-result-id field (the JSON IPC and MainThread effect paths use the
//!   inherent `ProvideSemanticTokensFullWithPrevious` helper instead).
//! - The StockRenderer-owned `$unregister` and `$emit*` notifications no longer
//!   reach Mountain; `emitInlineCompletionsChange` unification state is still
//!   pushed to the ext host directly from the configuration update path.
//! - The `resolvePasteFileData`/`resolveDocumentOnDropFileData` arms answer
//!   from `DataTransfer`'s per-request cache (`{ "buffer": <base64> }`); the
//!   bytes are only present while the originating provide forward is in flight
//!   and only when the renderer embedded them, so a missing request or data id
//!   fails explicitly instead of returning empty content.
//!
//! ## Layout
//!
//! - `Matches` and `CreateEffect` are the dispatcher leaf paths; `Registration`
//!   owns the legacy snake-case wire table; `CreateSupportEffect` owns the
//!   MainThread-delegated support wires.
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

#[path = "LanguageFeatures/CreateSupportEffect.rs"]
pub mod CreateSupportEffect;

#[path = "LanguageFeatures/Support.rs"]
pub mod Support;
