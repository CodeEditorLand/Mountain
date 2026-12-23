//! # GenericRequest::FileSystem::UnregisterProvider: remove an extension file-system provider
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: removes the
//!   registration identified by `handle` (object field or positional `0`), or
//!   by `scheme` (object field, positional `1`, or positional `0` when no
//!   handle is present), from `Environment::FileSystemProvider::Registry` and
//!   replies `{ "removed": <bool>, "success": true }`.
//! - `MUST` accept `$unregisterProvider(handle)`'s positional array and named
//!   object shapes (mechanism: `Registry::NumberAt` + `Parameters::Text`).
//! - An absent handle/scheme is a no-op answered with `"removed": false`; a
//!   removal of an unknown entry is not an error (mechanism: `match` on
//!   `Option`).
//! - `MUST` remove the registry entry before replying so later
//!   `fs.*`/`FileSystem.*` calls on the scheme return the unsupported-scheme
//!   error instead of calling a disposed provider.
//!
//! ## Limits
//!
//! - A handle that names a different provider than expected is still removed;
//!   the payload carries no scheme to cross-check.
//! - The bare `unregisterProvider` wire name is shared by several MainThread
//!   shapes (file system, search, speech, language models, chat artifacts).
//!   The ext-host handle pools are per-proxy, so a bare unregistration from
//!   another shape whose numeric handle collides with a registered file-system
//!   handle would remove that file-system entry. Relay should shape-qualify
//!   `MainThreadFileSystemShape/$unregisterProvider` to
//!   `unregisterFileSystemProvider` to eliminate the ambiguity; this handler
//!   cannot distinguish the callers from the payload alone.
//! - The reply carries no provider details beyond `removed`.

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::Registry;

/// Removes the provider registration and acknowledges it.
pub fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Handle = Registry::NumberAt(&Params, "handle", 0);

	let Scheme = {
		let Primary = super::super::Parameters::Text(&Params, "scheme", 1);

		match Primary.is_empty() {
			true => super::super::Parameters::Text(&Params, "scheme", 0),

			false => Primary,
		}
	};

	let Removed = match Handle {
		Some(Handle) => Registry::UnregisterByHandle(Handle).or_else(|| {
			match Scheme.trim().is_empty() {
				true => None,

				false => Registry::UnregisterByScheme(&Scheme),
			}
		}),

		None => match Scheme.trim().is_empty() {
			true => None,

			false => Registry::UnregisterByScheme(&Scheme),
		},
	};

	match Removed {
		Some(Registration) => super::Ok::Fn(
			RequestID,
			&json!({
				"handle": Registration.Handle,
				"removed": true,
				"scheme": Registration.Scheme,
				"success": true,
			}),
		),

		None => super::Ok::Fn(
			RequestID,
			&json!({
				"removed": false,
				"success": true,
			}),
		),
	}
}
