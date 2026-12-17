//! # Provider::JSONMap: shared vscode JSON to proto mappers
//!
//! ## What this is
//!
//! Maps the JSON shapes VS Code's extension host sends for hierarchy items
//! (`vscode.URI`, `vscode.Position`, `vscode.Range` and the shared item
//! fields) into the proto `Uri`, `Position`, `Range` and `Item` values.
//!
//! ## Why it exists
//!
//! `PrepareCallHierarchy` and `PrepareTypeHierarchy` read the same
//! extension-host JSON and differ only in the proto item type they build. One
//! mapper keeps the fallback rules in one place: `line`/`Line`,
//! `character`/`Character`, a `[start, end]` pair or `{ start, end }`, and
//! `external` or `scheme://authority/path`.
//!
//! ## What it refuses
//!
//! Nothing: an absent or malformed field maps to the proto default.

use serde_json::Value;
use ::Vine::Generated::{Position, Range, Uri};

/// Maps a serialized `vscode.URI` (object with `external`/`scheme`/`path`
/// fields, or a plain string) into the proto `URI`.
pub fn URI(URIValue:Option<&Value>) -> Option<Uri> {
	let V = URIValue?;

	if let Some(S) = M!(V |> Str) {
		return Some(Uri { value:S.to_string() });
	}

	if let Some(External) = M!(V |> Key("external") |> Texted) {
		return Some(Uri { value:External.to_string() });
	}

	let Scheme = M!(V |> Key("scheme") |> Texted |> Default);

	let Authority = M!(V |> Key("authority") |> Texted |> Default);

	let Path = M!(V |> Key("path") |> Texted |> Default);

	if Path.is_empty() {
		return None;
	}

	Some(Uri { value:format!("{}://{}{}", Scheme, Authority, Path) })
}

/// Maps a serialized `vscode.Position` into the proto `Position`.
pub fn Position(PositionValue:&Value) -> Position {
	Position {
		line:M!(PositionValue
			|> Key("line")
			|> Numbered
			|> Or_Else(|| M!(PositionValue |> Key("Line") |> Numbered))
			|> Default) as u32,

		character:M!(PositionValue
			|> Key("character")
			|> Numbered
			|> Or_Else(|| M!(PositionValue |> Key("Character") |> Numbered))
			|> Default) as u32,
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

	Some(Range {
		start:Some(Position(Start)),
		end:Some(Position(End)),
	})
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
		Name:M!(Texted(ItemValue, "name", "")).to_string(),

		Kind:M!(ItemValue |> Key("kind") |> Numbered |> Default) as u32,

		URI:URI(M!(ItemValue |> Key("uri"))),

		Range:Range(M!(ItemValue |> Key("range"))),

		SelectionRange:Range(M!(ItemValue |> Key("selectionRange"))),

		Detail:M!(Texted(ItemValue, "detail", "")).to_string(),
	}
}
