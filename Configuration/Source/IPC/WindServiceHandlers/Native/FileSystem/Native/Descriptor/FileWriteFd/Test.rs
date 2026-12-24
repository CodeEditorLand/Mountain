//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Test: ExtractBytes tests
//!
//! Proves `ExtractBytes` accepts bare arrays, `buffer` wrappers and index
//! maps, and refuses empty or out-of-range maps.
//!
//! Leaves: `TestBareArray`, `TestBufferWrapper`, `TestNestedBufferWrapper`,
//! `TestIndexMap`, `TestIndexMapOutOfRangeReturnsNone`,
//! `TestEmptyObjectReturnsNone`.

/// A bare number array yields its bytes.
mod TestBareArray;

/// A `{buffer}` wrapper yields the wrapped bytes.
mod TestBufferWrapper;

/// Nested `{buffer}` wrappers unwrap recursively.
mod TestNestedBufferWrapper;

/// A stringified index map yields bytes in index order.
mod TestIndexMap;

/// An index map with an index past its length is refused.
mod TestIndexMapOutOfRangeReturnsNone;

/// An empty object carries no payload and is refused.
mod TestEmptyObjectReturnsNone;
