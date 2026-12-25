//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer: paste/drop file data cache
//!
//! ## Contract
//!
//! - `Record(<requestId>, <dataTransfer>)`: walks the extHost `DataTransferDTO`
//!   (`{ items: [[mime, item], ...] }`), reads each item's `fileData`
//!   descriptor (`id`, `name`, `uri`, `data`/`bytes`) and stores the decoded
//!   bytes under `(requestId, dataId)`. `data` accepts a base64 string, a byte
//!   array or an object `{ buffer }`/`{ data }`; an item without readable bytes
//!   is skipped.
//! - `Resolve(<requestId>, <dataId>) -> Option<Vec<u8>>`: returns the bytes
//!   recorded for the request/data pair, or `None` when the request has
//!   completed, the item carried no bytes, or the id is unknown.
//! - `Release(<requestId>)`: removes every entry recorded for the request.
//! - `Hold(<requestId>) -> RequestGuard`: returns a drop guard that calls
//!   `Release` when it leaves scope, so a cancelled or dropped provider forward
//!   still removes its cached file data.
//! - `MUST` keep the entry alive only while the provider forward is in flight:
//!   `ProvidePasteEdits`/`ProvideDocumentOnDropEdits` record before the
//!   `$provide*` request and release after it settles, mirroring the upstream
//!   `DataTransferFileCache` lifetime (the extension resolves file data while
//!   its provider callback runs).
//! - `MUST` never hold the registry lock across an await: every function is
//!   synchronous and returns owned values.
//!
//! ## Limits
//!
//! - Process-local only: the cache is a `LazyLock<Mutex<...>>` static and is
//!   lost on restart; an abandoned request (for example a cancelled forward
//!   whose release path is skipped) leaves its entries until the process exits
//!   or a later request reuses the same numeric request id.
//! - Stores only file bytes; string/URI-list items and the
//!   `prepareDocumentPaste` data transfer are not cached because the extHost
//!   throws `NotImplementedError` for file resolution during prepare.
//! - Does not validate that the `dataId` belongs to the request's provider
//!   handle: the request id is the isolation key, as in upstream
//!   `DataTransferFileCache`.

pub mod Data;

pub mod Guard;

pub mod State;
