//! # CreateEffectForRequest::LanguageFeatures::Support::Shapes::PositionOf: position normaliser
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Position::Struct`: reads a `{ line, character }` (or
//!   `_line`/`_character`) zero-based value or a `{ lineNumber, column }`
//!   one-based value into the zero-based DTO position.
//!
//! ## Limits
//!
//! - Missing fields default to zero for zero-based input and one (which
//!   saturates to zero after conversion) for one-based input.

/// Reads a `{ line, character }` (or `_line`/`_character`) zero-based value or
/// a `{ lineNumber, column }` one-based value into the zero-based DTO
/// position.
pub fn Fn(Value:&Value) -> Position::Struct {
	let ZeroBased = Value.get("line").is_some()
		|| Value.get("character").is_some()
		|| Value.get("_line").is_some()
		|| Value.get("_character").is_some()
		|| Value.get("Line").is_some()
		|| Value.get("Character").is_some();

	let (Line, Character) = match ZeroBased {
		true => {
			let Line = Value
				.get("line")
				.or_else(|| Value.get("_line"))
				.or_else(|| Value.get("Line"))
				.and_then(Value::as_u64)
				.unwrap_or(0);

			let Character = Value
				.get("character")
				.or_else(|| Value.get("_character"))
				.or_else(|| Value.get("Character"))
				.and_then(Value::as_u64)
				.unwrap_or(0);

			(Line, Character)
		},

		false => {
			let Line =
				Value.get("lineNumber").and_then(Value::as_u64).unwrap_or(1);

			let Column =
				Value.get("column").and_then(Value::as_u64).unwrap_or(1);

			(Line.saturating_sub(1), Column.saturating_sub(1))
		},
	};

	Position::Struct { Column:Character as u32, LineNumber:Line as u32 }
}

use Common::LanguageFeature::DTO::Position;
use serde_json::Value;
