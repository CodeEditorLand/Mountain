//! # LibraryMountain::RPC::CocoonService::Provider::JSONMap: shared vscode JSON to proto mappers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `URI(Option<&Value>) -> Option<Uri>`, `Position(&Value) -> Position`,
//!   `Range(Option<&Value>) -> Option<Range>` and `Item(&Value) -> Item`: map
//!   the JSON shapes VS Code's extension host sends for hierarchy items into
//!   proto values.
//! - `MUST` accept both `line`/`Line` and `character`/`Character` spellings,
//!   and both `[start, end]` and `{ start, end }` ranges.
//! - `MUST` resolve a URI from a plain string, an `external` field, or
//!   `scheme://authority/path`.
//!
//! ## Limits
//!
//! - Absent or malformed fields map to a proto default or `None`; nothing is
//!   validated beyond the presence checks.
//!
//! Because: `PrepareCallHierarchy` and `PrepareTypeHierarchy` read the same
//! extension-host JSON and differ only in the proto item type they build.
//!
//! Cohesive mechanism: `URI`, `Position`, `Range` and `Item` share the
//! hierarchy-item fallback rules; splitting would duplicate them.

use serde_json::Value;
use Vine::Generated::{Position, Range, Uri};

/// Maps a serialized `vscode.URI` (object with `external`/`scheme`/`path`
/// fields, or a plain string) into the proto `Uri`, or `None` when no form
/// matches.
pub fn URI(URIValue:Option<&Value>) -> Option<Uri> {
	let V = URIValue?;

	match M!(V |> Str) {
		Some(S) => {
			return Some(Uri { value:S.to_string() });
		},

		None => {},
	}

	match M!(V |> Key("external") |> Texted) {
		Some(External) => {
			return Some(Uri { value:External.to_string() });
		},

		None => {},
	}

	let Scheme = M!(V |> Key("scheme") |> Texted |> Or(""));

	let Authority = M!(V |> Key("authority") |> Texted |> Or(""));

	let Path = M!(V |> Key("path") |> Texted |> Or(""));

	if Path.is_empty() {
		return None;
	}

	Some(Uri { value:format!("{}://{}{}", Scheme, Authority, Path) })
}

/// Maps a serialized `vscode.Position` into the proto `Position`.
pub fn Position(PositionValue:&Value) -> Position {
	Position {
		character:M!(Alias_Number(PositionValue, "character", "Character", 0))
			as u32,

		line:M!(Alias_Number(PositionValue, "line", "Line", 0)) as u32,
	}
}

/// Maps a serialized `vscode.Range` into the proto `Range`. extHostTypes
/// `Range.toJSON()` emits a `[start, end]` pair; plain provider objects
/// use `{ start, end }`.
pub fn Range(RangeValue:Option<&Value>) -> Option<Range> {
	let V = RangeValue?;

	let (Start, End) = match M!(V |> Arrayed) {
		Some(Pair) => (M!(Pair |> First)?, M!(Pair |> Key(1))?),

		None => (M!(V |> Key("start"))?, M!(V |> Key("end"))?),
	};

	Some(Range { end:Some(Position(End)), start:Some(Position(Start)) })
}

/// The fields shared by every hierarchy item proto message.
pub struct Item {
	/// Display name.
	pub Name:String,

	/// Symbol kind number.
	pub Kind:u32,

	/// Item URI.
	pub URI:Option<Uri>,

	/// Full item range.
	pub Range:Option<Range>,

	/// Selection range.
	pub SelectionRange:Option<Range>,

	/// Optional detail text.
	pub Detail:String,
}

/// Reads the shared item fields from a serialized hierarchy item.
pub fn Item(ItemValue:&Value) -> Item {
	Item {
		Detail:M!(ItemValue |> Key("detail") |> Texted |> Or("") |> Genic),

		Kind:M!(ItemValue |> Key("kind") |> Numbered |> Default) as u32,

		Name:M!(ItemValue |> Key("name") |> Texted |> Or("") |> Genic),

		Range:Range(M!(ItemValue |> Key("range"))),

		SelectionRange:Range(M!(ItemValue |> Key("selectionRange"))),

		URI:URI(M!(ItemValue |> Key("uri"))),
	}
}
