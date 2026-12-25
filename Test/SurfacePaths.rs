//! # LibraryMountain::Test::SurfacePaths: VSCode surface path and identity checks
//!
//! ## Contract
//!
//! - `VSCode_Uri_Surfaces_Resolve_To_Their_Source_Files`: for each moved
//!   `SURFACE` (`parse`, `file`, `revive`, `toJSON`, `percentDecode`, `from`
//!   and `MarshalledID::URI`),
//!   `Common::Surface::Path::Build::SourceFile::Fn(SURFACE)` equals
//!   `Configuration/Source/<SURFACE>.rs`, that source file exists, and
//!   `Common::Surface::Identity::Classify::Check::Fn(SURFACE)` returns
//!   `Ok(Common::Surface::Identity::Kind::Enum::VSCode)`.
//! - `VSCode_Utility_Surfaces_Resolve_To_Their_Source_Files`: the same checks
//!   for the moved contextkey when-clause (`ContextKeyExpr::deserialize`), text
//!   position-offset (`PositionOffsetTransformer::getOffset`), glob-pattern
//!   wire extraction (`GlobPattern::to`) and language-id extension map
//!   (`LanguageDetectionService::getLanguageId`) surfaces.
//! - `Derived_ModuleTrees_Match_Their_Source_Files`: every surface in the
//!   compile-time `Implemented` lists of `VSCodeAPI`, `ExtHostRPC` and `VSCode`
//!   (derived by `Grammar::ModuleTree!`) resolves to an existing Source file
//!   and passes `Identity::Classify::Check::Fn`; every surface in
//!   `VSCodeAPI::Missing` and `ExtHostRPC::Missing` has no Source file, and
//!   `VSCode::Missing` is empty.
//!
//! ## Limits
//!
//! - Static source-path and grammar checks only; it does not exercise the URI
//!   payload builders, URI percent-decoding/wire parsing, GlobPattern wire
//!   extraction, the language-id extension map, or the moved contextkey/text
//!   helpers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "SurfacePaths/Surface.rs"]
pub mod Surface;
