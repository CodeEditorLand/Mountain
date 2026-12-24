//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Test: path extraction tests
//!
//! Leaves: `TestPlainStringPassthrough`, `TestFSPathPreferredOverPath`,
//! `TestPathPercentDecoding`, `TestExternalStripsFileScheme`,
//! `TestNumericInputErrors`, `TestEmptyObjectErrors`.

/// A plain string argument is returned unchanged.
mod TestPlainStringPassthrough;

/// `fsPath` wins over `path` when both are present.
mod TestFSPathPreferredOverPath;

/// A percent-encoded `path` is decoded as UTF-8.
mod TestPathPercentDecoding;

/// A `file://` `external` has the scheme stripped.
mod TestExternalStripsFileScheme;

/// A numeric argument is refused with the path error message.
mod TestNumericInputErrors;

/// An object with no path field is refused with the path error message.
mod TestEmptyObjectErrors;
