//! # LibraryMountain::VSCode: VS Code module/symbol surface tree
//!
//! ## Contract
//!
//! - Declares the `VSCode/<module-path>/<Symbol>/<member>` surfaces for
//!   Mountain's hand-coded VS Code module/symbol payload builders: one file per
//!   surface under `Configuration/Source/VSCode/<module-path>/<Symbol>/
//!   <member>.rs`, reached through inline modules and `#[path]` leaves.
//! - `base::common::uri::URI::parse::Fn` (surface
//!   `VSCode/base/common/uri/URI/parse`): parses a URL string into a tagged URI
//!   payload.
//! - `base::common::uri::URI::file::{Fn, URL, ToPath, FromRequest}` (surface
//!   `VSCode/base/common/uri/URI/file`): builds and reads `file://` URI payloads
//!   and native paths.
//! - `base::common::uri::URI::revive::Fn` (surface
//!   `VSCode/base/common/uri/URI/revive`): coerces a raw field into a tagged
//!   URI payload.
//! - `base::common::uri::URI::toJSON::Fn` (surface
//!   `VSCode/base/common/uri/URI/toJSON`): tags a URI payload for revival.
//! - `base::common::marshallingIDs::MarshalledID::URI::Value` (surface
//!   `VSCode/base/common/marshallingIDs/MarshalledID/URI`): the
//!   `MarshalledID.URI` constant.
//! - `editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::{ComputeLineOffsets, LinePosToOffset}`
//!   (surface
//!   `VSCode/editor/common/core/text/positionToOffsetImpl/PositionOffsetTransformer/getOffset`):
//!   computes line-start byte offsets and resolves a UTF-16 position to a byte
//!   offset for text edits.
//! - `platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::{Parse, Evaluate, EvaluateClause, SpecificityOf, NormalizeKeyExpression}`
//!   (surface
//!   `VSCode/platform/contextkey/common/contextkey/ContextKeyExpr/deserialize`):
//!   parses and evaluates `when` clauses against a context snapshot.
//! - `MUST` keep each leaf's `#[path]` aligned with its surface id so
//!   `Common::Surface::Path::SourceFile(SURFACE)` names the same file
//!   (mechanism: `Test/SurfacePaths.rs`).
//!
//! ## Limits
//!
//! - Declaration tree only; the leaf files own the builders.
//! - Only the URI payload builders plus the contextkey when-clause and text
//!   position-offset helpers are declared here; other VS Code module/symbol
//!   surfaces are not re-homed yet.

/// `base` module path.
pub mod base {
	/// `common` module path.
	pub mod common {
		/// `uri` module path.
		pub mod uri {
			/// `URI` symbol.
			pub mod URI {
				/// `VSCode/base/common/uri/URI/parse` surface.
				#[path = "parse.rs"]
				pub mod parse;

				/// `VSCode/base/common/uri/URI/file` surface.
				#[path = "file.rs"]
				pub mod file;

				/// `VSCode/base/common/uri/URI/revive` surface.
				#[path = "revive.rs"]
				pub mod revive;

				/// `VSCode/base/common/uri/URI/toJSON` surface.
				#[path = "toJSON.rs"]
				pub mod toJSON;
			}
		}

		/// `marshallingIDs` module path.
		pub mod marshallingIDs {
			/// `MarshalledID` symbol.
			pub mod MarshalledID {
				/// `VSCode/base/common/marshallingIDs/MarshalledID/URI`
				/// surface.
				#[path = "URI.rs"]
				pub mod URI;
			}
		}
	}
}

/// `editor` module path.
pub mod editor {
	/// `common` module path.
	pub mod common {
		/// `core` module path.
		pub mod core {
			/// `text` module path.
			pub mod text {
				/// `positionToOffsetImpl` module path.
				pub mod positionToOffsetImpl {
					/// `PositionOffsetTransformer` symbol.
					pub mod PositionOffsetTransformer {
						/// `VSCode/editor/common/core/text/
						/// positionToOffsetImpl/PositionOffsetTransformer/
						/// getOffset` surface.
						#[path = "getOffset.rs"]
						pub mod getOffset;
					}
				}
			}
		}
	}
}

/// `platform` module path.
pub mod platform {
	/// `contextkey` module path.
	pub mod contextkey {
		/// `common` module path.
		pub mod common {
			/// `contextkey` module path.
			pub mod contextkey {
				/// `ContextKeyExpr` symbol.
				pub mod ContextKeyExpr {
					/// `VSCode/platform/contextkey/common/contextkey/
					/// ContextKeyExpr/deserialize` surface.
					#[path = "deserialize.rs"]
					pub mod deserialize;
				}
			}
		}
	}
}
