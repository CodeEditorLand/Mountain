//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::GetValue: cache read
//!
//! ## Contract
//!
//! - `GetConfigurationValue(<Environment>, <Section>, <Overrides>) ->
//!   Result<Value, Error_Common::Enum>`: reads the shared
//!   `Loading::EffectiveConfigurationForRead` result (merged defaults + user +
//!   workspace + single-folder layer, overlaid with the workspaceFolder layer
//!   selected by `Overrides.Resource`, then the in-memory `Memory` layer), then
//!   walks nested keys; `None` returns the whole effective object,
//!   `Some("a.b.c")` walks nested keys.
//! - `MUST` overlay `[<language>]` and multi-identifier `[a][b]` block values
//!   when `OverrideIdentifier` is set; language-scoped values take precedence
//!   over base values and merge recursively when both sides are objects.
//! - `MUST` select the folder scope from `Overrides.Resource`: the containing
//!   folder's `.vscode/settings.json` when the resource lies inside an open
//!   folder, every open folder in index order when no resource is given, and no
//!   folder layer for a resource outside every open folder.
//! - Missing intermediate or leaf keys yield `Value::Null` and log a warning
//!   (mechanism: `match` returning `Ok(Value::Null)`), not an error.
//!
//! ## Limits
//!
//! - The base cache includes folder layers only for a single-folder workspace
//!   (where `.vscode/settings.json` is the workspace settings file). In a
//!   multi-root workspace the base is defaults + user + workspace and the
//!   folder layer is applied per read, so a resource outside every open folder
//!   sees no folder scope and a resource inside one folder sees only that
//!   folder's layer.
//! - Freshness of the folder layer depends on the 250 ms settings parse cache;
//!   freshness of the base tree depends on `Loading`.
//! - A `Memory`-target override is applied after the workspaceFolder layer, so
//!   it wins over a folder setting for the same key.
//! - A language block only overrides keys present at the requested section;
//!   absent language values fall back to the base value.

/// LookupDotted.
pub mod LookupDotted;

/// GetConfigurationValue.
pub mod GetConfigurationValue;

use Common::{
	Configuration::DTO::{Overrides, Overrides::Struct},
	Error::Common as Error_Common,
};

use serde_json::Value;

use crate::dev_log;
