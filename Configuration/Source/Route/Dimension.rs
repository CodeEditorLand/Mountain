//! # LibraryMountain::Route::Dimension: the four route dimensions
//!
//! ## Contract
//!
//! - `Shell`, `Workbench`, `ExtensionHost` and `Transport`: each dimension is a
//!   module with `Enum`, `As_Str::Fn` and `From_Str::Fn`.
//! - `MUST NOT` duplicate the dimension spellings: every consumer reads the
//!   resolved `Route::Record::RouteRecordRow`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each dimension.

pub mod ExtensionHost;

pub mod Shell;

pub mod Transport;

pub mod Workbench;
