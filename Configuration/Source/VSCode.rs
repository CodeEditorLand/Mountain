//! # LibraryMountain::VSCode: VS Code module/symbol surface tree
//!
//! ## Contract
//!
//! - Derives the `VSCode/<module-path>/<Symbol>/<member>` module tree at
//!   compile time with `Grammar::ModuleTree!` from the one-file-per-surface
//!   tree under `Configuration/Source/VSCode/<module-path>/<Symbol>/
//!   <member>.rs`; there is no hand-authored inline-module list.
//! - Each surface file is its surface's router: the primary item stays in
//!   `<member>.rs` and secondary items live as nameless leaves under the
//!   same-named `<member>/` directory (`Grammar::ModuleTree!` derives the
//!   surface from `<member>.rs` and skips the child directory).
//! - `base::common::uri::URI::parse::Fn` (surface
//!   `VSCode/base/common/uri/URI/parse`): parses a URL string into a tagged URI
//!   payload.
//! - `base::common::uri::URI::file::{Fn, URL::Fn, ToPath::Fn, FromRequest::Fn}`
//!   (surface `VSCode/base/common/uri/URI/file`): builds and reads `file://`
//!   URI payloads and native paths.
//! - `base::common::uri::URI::revive::Fn` (surface
//!   `VSCode/base/common/uri/URI/revive`): coerces a raw field into a tagged
//!   URI payload.
//! - `base::common::uri::URI::toJSON::Fn` (surface
//!   `VSCode/base/common/uri/URI/toJSON`): tags a URI payload for revival.
//! - `base::common::uri::URI::percentDecode::Fn` (surface
//!   `VSCode/base/common/uri/URI/percentDecode`): decodes `%XX` escapes in URI
//!   paths (upstream `vs/base/common/uri.ts` `percentDecode`).
//! - `base::common::uri::URI::from::Fn` (surface
//!   `VSCode/base/common/uri/URI/from`): parses a wire URI (string, `external`,
//!   or `scheme` + `path`) into a `url::Url` (upstream `vs/base/common/uri.ts`
//!   `URI.from`, with `URI.parse`/`URI.revive` wire forms).
//! - `base::common::marshallingIDs::MarshalledID::URI::Value::Const` (surface
//!   `VSCode/base/common/marshallingIDs/MarshalledID/URI`): the
//!   `MarshalledID.URI` constant.
//! - `editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::{ComputeLineOffsets::Fn, LinePosToOffset::Fn}`
//!   (surface
//!   `VSCode/editor/common/core/text/positionToOffsetImpl/PositionOffsetTransformer/getOffset`):
//!   computes line-start byte offsets and resolves a UTF-16 position to a byte
//!   offset for text edits.
//! - `platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::{Parse::Fn, Evaluate::Fn, Evaluate::EvaluateClause::Fn, Key::SpecificityOf::Fn, Key::NormalizeKeyExpression::Fn}`
//!   (surface
//!   `VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize`):
//!   parses and evaluates `when` clauses against a context snapshot.
//! - `workbench::api::common::extHostTypeConverters::GlobPattern::to::{ExtractGlobPattern::Fn, ExtractRelativeBase::Fn}`
//!   (surface
//!   `VSCode/workbench/api/common/extHostTypeConverters/GlobPattern/to`):
//!   extracts the glob string and relative base from a VS Code `GlobPattern`
//!   wire value (upstream `vs/workbench/api/common/extHostTypeConverters.ts`
//!   `GlobPattern.to`).
//! - `workbench::services::languageDetection::browser::languageDetectionWorkerServiceImpl::LanguageDetectionService::getLanguageId::Fn`
//!   (surface
//!   `VSCode/workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl/LanguageDetectionService/getLanguageId`):
//!   maps a file extension to a language identifier (upstream
//!   `vs/workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl.ts`
//!   `LanguageDetectionService.getLanguageId`).
//! - `MUST` derive each leaf's `#[path]` from its Source path so
//!   `Common::Surface::Path::Build::SourceFile::Fn(SURFACE)` names the same
//!   file (mechanism: `Grammar::ModuleTree!` + `Test/SurfacePaths.rs`).
//!
//! ## Limits
//!
//! - Declaration tree only; the surface files and their child leaves own the
//!   builders.
//! - Only the URI payload builders, URI percent-decoding and wire parsing,
//!   GlobPattern wire extraction, the language-id extension map, the contextkey
//!   when-clause and the text position-offset helpers are declared here; other
//!   VS Code module/symbol surfaces are not re-homed yet.
//! - No surface table carries `VSCode/*` rows, so the Source file set is the
//!   data: a surface with no file is not declared, and `Missing` is empty.

// The VS Code module/symbol module tree, derived at compile time from the
// files under `Configuration/Source/VSCode` by `Grammar::ModuleTree!`. A new
// surface file is declared without editing this file; the leaf `#[path]`
// matches `Common::Surface::Path::Build::SourceFile::Fn(SURFACE)`.
Grammar::ModuleTree! {
	Directory: "Configuration/Source/VSCode",

	Family: "VSCode",
}
