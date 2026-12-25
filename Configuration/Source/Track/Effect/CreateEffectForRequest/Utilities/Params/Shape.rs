//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Shape: shape adapters and URI conversion
//!
//! ## Contract
//!
//! - `ArrayUnwrap::Fn`, `URIFromParams::Fn`, `EnsureArray::Fn`: shape adapters
//!   for array-or-bare parameters.
//! - `StripFileURI::Fn(&str) -> PathBuf`: converts a `file://` URI (or bare
//!   path) to a native path through `URL::to_file_path`, so percent escapes and
//!   the Windows `/C:/...` drive form become a filesystem path.
//!
//! ## Limits
//!
//! - Does not coerce between shapes except where the leaves say so.

/// `ArrayUnwrap` adapter.
pub mod ArrayUnwrap;

/// `URIFromParams` adapter.
pub mod URIFromParams;

/// `EnsureArray` adapter.
pub mod EnsureArray;

/// `StripFileURI` converter.
pub mod StripFileURI;
