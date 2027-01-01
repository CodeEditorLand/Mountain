//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Key::NormalizeKeyExpression: canonical key expression

/// Normalise a key expression for equality comparison: lowercase, alias
/// modifiers to canonical names (`cmd`, `ctrl`, `shift`, `alt`), order
/// modifiers canonically within each stroke (VS Code's `ctrl shift alt
/// cmd` order), and separate chord strokes with single spaces.
/// `"CMD+Shift+p"` and `"meta+shift+P"` both normalise to
/// `"shift+cmd+p"`.
pub(crate) fn Fn(Expression: &str) -> String {
	Expression
		.split_whitespace()
		.map(|Stroke| {
			let mut Modifiers: Vec<&str> = Vec::new();

			let mut BaseKey = String::new();

			for Part in Stroke.split('+') {
				let Lower = Part.trim().to_lowercase();

				match Lower.as_str() {
					"ctrl" | "control" => Modifiers.push("ctrl"),
					"shift" => Modifiers.push("shift"),
					"alt" | "option" | "opt" => Modifiers.push("alt"),
					"cmd" | "command" | "meta" | "super" | "win" => {
						Modifiers.push("cmd")
					},
					"" => {},
					_ => BaseKey = Lower,
				}
			}

			Modifiers.sort_by_key(|Name: &&str| {
				match *Name {
					"ctrl" => 0,
					"shift" => 1,
					"alt" => 2,
					_ => 3,
				}
			});

			Modifiers.dedup();

			if BaseKey.is_empty() {
				Modifiers.join("+")
			} else if Modifiers.is_empty() {
				BaseKey
			} else {
				format!("{}+{}", Modifiers.join("+"), BaseKey)
			}
		})
		.collect::<Vec<String>>()
		.join(" ")
}
