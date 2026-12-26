//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::EmbeddedETag: embedded asset ETag
//!
//! ## Contract
//!
//! - `Fn(<CleanPath>, <Bytes>) -> String`: returns a memoized weak ETag
//!   `W/"<hash>-<len>"` for embedded asset bytes.
//!
//! ## Limits
//!
//! - Memoization is keyed only by path and does not invalidate when the bytes
//!   change.

/// Weak ETag for embedded (asset_resolver) bytes. Embedded assets have no
/// mtime, so hash the content once per path and memoize the tag; the format
/// matches the mmap-cache `W/"<a>-<b>"` shape. Memoization is keyed only by
/// path and does not invalidate when the bytes change.
pub(super) fn Fn(CleanPath:&str, Bytes:&[u8]) -> String {

	static Tags:OnceLock<BBTreeMap<String, String>> = OnceLock::new();

	let Map = Tags.get_or_init(|| BBTreeMap::new());

	match Map.read(CleanPath, |_, Tag| Tag.clone()) {
		Some(Existing) => {
			return Existing;
		},

		None => {},
	}

	let mut Hash = std::collections::hash_map::DefaultHasher::new();

	Hash.write(Bytes);

	let Tag = format!("W/\"{:x}-{:x}\"", Hash.finish(), Bytes.len());

	let _ = Map.insert(CleanPath.to_string(), Tag.clone());

	use std::{hash::Hasher, sync::OnceLock};

	use bbtree::BBTreeMap;

	Tag
}
