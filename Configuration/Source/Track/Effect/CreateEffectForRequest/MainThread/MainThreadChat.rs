//! # CreateEffectForRequest::MainThread::Families::MainThreadChat: stateful chat family
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for the MainThread chat methods: agent
//!   registration/update, participant-detection, session-customization,
//!   prompt-file, context-provider, session-item-controller, session-content,
//!   debug-log, output-renderer, status-entry, quota, input-notification and
//!   chat-progress methods.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Chat`:
//!   agents, provider registrations, session item controllers, sessions and
//!   their items, input states, context items, debug events, status entries,
//!   quotas and notifications.
//! - `MUST` remove every child record when its owner unregisters: removing a
//!   session item controller drops its sessions/input states, removing a
//!   context provider drops its items, removing a debug-log provider drops its
//!   events, and removing a session content provider drops its options.
//! - `MUST` answer every notification with `null`;
//!   `executeChatContextItemCommand` records the invocation and returns `null`.
//! - `MUST` pull prompt-file provider resources from the extension host:
//!   `registerPromptFileProvider` and `onDidChangePromptFiles` reverse-call
//!   Cocoon `ExtHostChatProvider$providePromptFiles`
//!   (`ExtHostChatAgents2.$providePromptFiles(handle, type, context, token)`),
//!   normalize each resource into the matching `Chat.*` DTO shape and merge it
//!   into `Chat.CustomAgents` (`agent`), `Chat.Instructions` (`instructions`),
//!   `Chat.Skills` (`skill`), `Chat.Hooks` (`hook`) or the per-handle
//!   `PromptFiles["<handle>:resources"]` slot (`prompt`). The `provide*`
//!   getters pull any provider that has not been pulled yet before answering,
//!   so the ext host's `getCustomAgents()`/`getInstructions()`/`getSkills()`/
//!   `getHooks()` observe real provider resources. A change also sends the
//!   matching `ExtHostChatAgents2.$onDidChangeCustomAgents`/`Instructions`/
//!   `Skills`/`Hooks` notification so the ext host clears its cache and fires
//!   the extension-facing change event.
//! - Refuses an empty handle/resource by dropping the update (mechanism: `if`
//!   guards).
//!
//! ## Limits
//!
//! - Intentional divergence: no `sky://chat/*` channel exists, so state is not
//!   forwarded to the renderer; the workbench chat UI reads from its own
//!   services and the ext-host callbacks above travel through the Cocoon
//!   reverse routes (`ExtHostChatAgents2$*`/`ExtHostChatProvider$*`). Adding a
//!   channel requires a live Sky listener; none exists until a chat bridge is
//!   built.
//! - `provideCustomAgents`/`provideHooks`/`provideInstructions`/
//!   `providePlugins`/ `provideSkills`/`provideSlashCommands` return the
//!   resources stored in the matching `Chat.*` registry and merge any resource
//!   array carried by the request payload into that registry (keyed by URI,
//!   then name, then id). Mountain still has no built-in contributions. Slash
//!   commands and agent plugins have no ext-host prompt-file provider callback
//!   (their ext-host `provideSlashCommands`/`providePlugins` getters call back
//!   into these Mountain handlers), so those two registries still fill only
//!   from pushed payloads. Prompt-file pulls time out after 15 s and a failed
//!   pull leaves the provider unpulled so a later getter retries; the provider
//!   change notification is fire-and-forget.
//! - Sessions and debug events are retained until their controller/provider is
//!   removed.
//! - Shared chat helpers live under `Resources` (`ResourceKey::Fn`,
//!   `ProvideResources::Fn`) and `PromptFiles` (`NormalizePromptResource::Fn`,
//!   `PromptFileRegistry::Fn`, `PullPromptFileResources::Fn`,
//!   `EnsurePromptFileResources::Fn`, `NotifyPromptFileChange::Fn`).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Chat family method predicate.
#[path = "MainThreadChat/Matches.rs"]
pub mod Matches;

/// Chat family effect constructor.
#[path = "MainThreadChat/CreateEffect.rs"]
pub mod CreateEffect;

/// Chat resource registry helpers (key reader, `provide*` payload merge).
#[path = "MainThreadChat/Resources.rs"]
pub mod Resources;

/// Prompt-file provider helpers (normalize, registry lookup, pull, sweep,
/// change notification).
#[path = "MainThreadChat/PromptFiles.rs"]
pub mod PromptFiles;
