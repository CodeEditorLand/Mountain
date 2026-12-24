//! # CreateEffectForRequest::Configuration: the configuration methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `config.get`, `config.update`,
//!   `Configuration.Inspect`, `Configuration.Update`, the MainThread
//!   configuration methods `updateConfigurationOption` and
//!   `removeConfigurationOption`, and their `$`-prefixed aliases.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - State machine: `Initialized` (the provider's merged configuration is
//!   ready) -> `ValueUpdated` (`Provider::Trait::UpdateConfigurationValue`
//!   succeeded) -> `ConfigurationChanged` (the provider emits one
//!   `sky://configuration/changed` for Sky and sends Cocoon one
//!   `configuration.changed` carrying the full `IConfigurationInitData`
//!   snapshot plus vanilla `IConfigurationChange { keys, overrides }`). A
//!   failed provider write stays at `Initialized` and emits nothing.
//! - Invariant: every successful update produces one full configuration
//!   snapshot (`defaults`, `userLocal`, `workspace`, per-folder `folders` and
//!   language `overrides`) and one change `{ keys, overrides }`. The effect
//!   itself does not emit or send a second copy; the provider write is the
//!   single notifier, so Sky listeners and `onDidChangeConfiguration` fire
//!   once.
//! - `Configuration.Update` accepts both the MainThreadConfiguration positional
//!   shapes (`[target, key, value, overrides, scopeToLanguage]` for update and
//!   `[target, key, overrides, scopeToLanguage]` for remove) and the legacy
//!   `[key, value, target]` shape. MainThread targets use the extHost internal
//!   `ConfigurationTarget` numbering (`2`=User, `3`=UserLocal, `4`=UserRemote,
//!   `5`=Workspace, `6`=WorkspaceFolder, `8`=Memory); legacy targets use
//!   `0`=User, `1`=Workspace, `2`=WorkspaceFolder.
//! - `updateConfigurationOption` / `$updateConfigurationOption` and
//!   `removeConfigurationOption` / `$removeConfigurationOption` accept the
//!   MainThreadConfiguration positional shape. `removeConfigurationOption`
//!   sends a null value, which the provider treats as key removal.
//! - Language overrides (`overrides.overrideIdentifier`) are forwarded to the
//!   provider and reported in `change.overrides` as `[[identifier, [key]]]`;
//!   `scopeToLanguage: false` drops the language identifier so the write
//!   targets the base key; `scopeToLanguage: true` always writes the language
//!   block; `scopeToLanguage: undefined` (`None`) writes the base key unless
//!   the target already has a language override for the key, in which case the
//!   provider writes the language block.
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//! - `config.get` and `Configuration.Inspect` accept the object shape `{ key |
//!   section, overrides? }` and the positional `[key, overrides?]` shape; the
//!   overrides (`resource`, `overrideIdentifier`) are forwarded to
//!   `InspectConfigurationValue` so folder and language-scoped inspection is
//!   answered for the requested scope instead of always the base scope.
//! - The target, overrides, request and operation helpers live in the `Target`,
//!   `Overrides`, `Request` and `Operation` category routers.
//!
//! ## Limits
//!
//! - Does not roll back or report provider notification failures; only the
//!   provider update error is returned.
//! - Does not add a `workspaceFolder` scope field beyond vanilla
//!   `IConfigurationInitData`'s per-folder `folders` pairs; the provider writes
//!   `WorkspaceFolder` to the open folder containing `overrides.resource`,
//!   falling back to the first open folder when it is absent or unmatched.
//! - Does not fire when the provider rejects the write (`Default`/`Policy`,
//!   missing paths or folders, or serialization failures).
//! - Does not derive a target when the extHost sends `null` (omitted target);
//!   defaults to `Target::Enum::User` instead of vanilla's resource/workspace
//!   derivation.
//! - The `scopeToLanguage: undefined` fallback is resolved by the provider
//!   against the target's existing language override; this effect forwards the
//!   raw `Option<bool>` and does not inspect the target itself.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Configuration method predicate.
#[path = "Configuration/Matches.rs"]
pub mod Matches;

/// Configuration effect constructor.
#[path = "Configuration/CreateEffect.rs"]
pub mod CreateEffect;

/// Configuration target mapping helpers.
#[path = "Configuration/Target.rs"]
pub mod Target;

/// Configuration overrides parsing helpers.
#[path = "Configuration/Overrides.rs"]
pub mod Overrides;

/// Configuration request parsing helpers.
#[path = "Configuration/Request.rs"]
pub mod Request;

/// Configuration inspection and update operations.
#[path = "Configuration/Operation.rs"]
pub mod Operation;
