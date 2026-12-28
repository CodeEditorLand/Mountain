//! # LibraryMountain::Binary::Build::Builder::Scheme::Embedded_Cache: decompressed embedded-asset cache
//!
//! ## Contract
//!
//! - `Get::Fn(<Path>) -> Option<Arc<[u8]>>`: returns the decompressed bytes of
//!   an embedded asset previously stored by `Insert::Fn` under the same
//!   normalized path.
//! - `Insert::Fn(<Path>, <Bytes>)`: stores one decompressed asset while the
//!   cache stays within `Budget::Const` bytes and `MaxEntries::Const` entries;
//!   exceeding either clears the cache before inserting, and an entry larger
//!   than `MaxEntry::Const` is not stored. The stored value is the shared
//!   `Arc<[u8]>` the caller keeps for the current response.
//! - `MUST` be consulted only when no live dev URL is active: embedded bytes
//!   are immutable for the process lifetime, while a dev build may serve fresh
//!   files from disk (`Dev_Active::Fn`).
//!
//! ## Limits
//!
//! - Process-local and in-memory only; clearing drops the cache's references,
//!   so entries already handed out stay valid until the response is sent.
//! - A poisoned lock is treated as a miss / no-op; the cache never fails a
//!   request.
//! - Tauri's embedded asset map stores brotli-compressed bytes and decompresses
//!   on every `asset_resolver().get()`; this cache keeps the decompressed bytes
//!   of the hot shell/webview assets so repeated loads pay one copy into the
//!   response body instead of a decompression.
//!
//! Because: the embedded frontend is immutable per binary, so its decompressed
//! form is static knowledge the process can reuse across requests.

/// Maximum total decompressed bytes kept in the cache.
const BUDGET:usize = 96 * 1024 * 1024;

/// Maximum size of one cached asset.
const MAX_ENTRY:usize = 16 * 1024 * 1024;

/// Maximum number of cached assets.
const MAX_ENTRIES:usize = 4096;

/// Return the cached decompressed bytes for `Path`, if present.
pub(crate) fn Get(Path:&str) -> Option<std::sync::Arc<[u8]>> {

	let Guard = Store().lock().ok()?;

	Guard.get(Path).cloned()
}

/// Store the decompressed bytes of `Path`, keeping the cache within budget.
pub(crate) fn Insert(Path:&str, Bytes:std::sync::Arc<[u8]>) {

	if Bytes.len() > MAX_ENTRY {
		return;
	}

	let Ok(mut Guard) = Store().lock() else {
		return;
	};

	let Current:usize = Guard.values().map(|Value| Value.len()).sum();

	if Current.saturating_add(Bytes.len()) > BUDGET
		|| Guard.len() >= MAX_ENTRIES
	{
		Guard.clear();
	}

	let _ = Guard.insert(Path.to_string(), Bytes);
}

/// The process-wide decompressed-asset map.
fn Store() -> &'static std::sync::Mutex<
	std::collections::HashMap<String, std::sync::Arc<[u8]>>,

> {

	static STORE:std::sync::OnceLock<
		std::sync::Mutex<
			std::collections::HashMap<String, std::sync::Arc<[u8]>>,

		>,

	> = std::sync::OnceLock::new();

	STORE
		.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}
