//! # CreateEffectForRequest::Configuration::Target: configuration target mapping
//!
//! ## Contract
//!
//! - `TargetFromInternal::Fn(Option<u64>) -> Target::Enum`: maps the extHost
//!   internal `ConfigurationTarget` number (`2`=User, `3`=UserLocal,
//!   `4`=UserRemote, `5`=Workspace, `6`=WorkspaceFolder, `7`=Default,
//!   `8`=Memory) to Common's target.
//! - `TargetFromLegacy::Fn(Option<u64>) -> Target::Enum`: maps the legacy
//!   Sky/Wind target number (`0`=User, `1`=Workspace, `2`=WorkspaceFolder) to
//!   Common's target.
//! - `LegacyTargetOf::Fn(Option<&Value>) -> Target::Enum`: maps a legacy target
//!   value that may be a number or a variant name.
//!
//! ## Limits
//!
//! - Unknown targets default to `Target::Enum::User`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// ExtHost internal target number mapping.
#[path = "Target/TargetFromInternal.rs"]
pub mod TargetFromInternal;

/// Legacy Sky/Wind target number mapping.
#[path = "Target/TargetFromLegacy.rs"]
pub mod TargetFromLegacy;

/// Legacy target value mapping.
#[path = "Target/LegacyTargetOf.rs"]
pub mod LegacyTargetOf;
