//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::TransformSnippet: snippet variable transform
//!
//! ## Contract
//!
//! - `Fn(Value, Regex, Format, Options) -> String`: applies a snippet
//!   `${name/regex/format/options}` transform to `Value`. `Regex` is compiled
//!   with the `i`, `m` and `s` option flags; without `g` only the first match
//!   is replaced, with `g` every match is replaced. An invalid regex returns
//!   `Value` unchanged.
//! - `Format` supports `$1`/`${1}`/`$0`/`${0}`/`$name`/`${name}` capture
//!   references, `$$` for a literal `$`, `\n`/`\t`/`\r`/`\x` escapes, and the
//!   capture modifiers `${1:/upcase}`, `${1:/downcase}`, `${1:/capitalize}`,
//!   `${1:+if}`, `${1:-else}` and `${1:?if:else}` (including nested format
//!   references in the branch text).
//!
//! ## Limits
//!
//! - Transform modifiers other than the listed case and conditional forms are
//!   ignored (the capture text is emitted unchanged).
//! - JavaScript-only regex features unsupported by the `regex` crate make the
//!   regex invalid, so the value is returned unchanged rather than failing.
//! - `${n}` inside a conditional branch is expanded relative to the same match;
//!   it does not re-run the regex.

/// Applies a snippet regex transform to `Value`.
pub fn Fn(Value:&str, Regex:&str, Format:&str, Options:&str) -> String {
	let mut Builder = regex::RegexBuilder::new(Regex);

	Builder.case_insensitive(Options.contains('i'));

	Builder.multi_line(Options.contains('m'));

	Builder.dot_matches_new_line(Options.contains('s'));

	let Ok(Compiled) = Builder.build() else {
		return Value.to_string();
	};

	if Options.contains('g') {
		Compiled
			.replace_all(Value, |Captures:&regex::Captures| {
				ExpandFormat(Captures, Format)
			})
			.into_owned()
	} else {
		Compiled
			.replacen(Value, 1, |Captures:&regex::Captures| {
				ExpandFormat(Captures, Format)
			})
			.into_owned()
	}
}

/// Expands one format string against the current match captures.
fn ExpandFormat(Captures:&regex::Captures, Format:&str) -> String {
	let Chars:Vec<char> = Format.chars().collect();

	let mut Out = String::new();

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		if Char == '\\' && Index + 1 < Chars.len() {
			Out.push(match Chars[Index + 1] {
				'n' => '\n',

				't' => '\t',

				'r' => '\r',

				Other => Other,
			});

			Index += 2;

			continue;
		}

		if Char != '$' {
			Out.push(Char);

			Index += 1;

			continue;
		}

		let Next = Chars.get(Index + 1).copied();

		if Next == Some('$') {
			Out.push('$');

			Index += 2;

			continue;
		}

		if Next == Some('{') {
			let mut End = Index + 2;

			let mut Depth = 1usize;

			while End < Chars.len() {
				if Chars[End] == '{' {
					Depth += 1;
				} else if Chars[End] == '}' {
					Depth -= 1;

					if Depth == 0 {
						break;
					}
				}

				End += 1;
			}

			if Depth != 0 {
				Out.push('$');

				Index += 1;

				continue;
			}

			let Body:String = Chars[Index + 2..End].iter().collect();

			match ExpandBody(Captures, &Body) {
				Some(Text) => Out.push_str(&Text),

				None => {
					Out.push_str("${");

					Out.push_str(&Body);

					Out.push('}');
				},
			}

			Index = End + 1;

			continue;
		}

		if matches!(Next, Some(Each) if Each.is_ascii_alphanumeric() || Each == '_')
		{
			let mut End = Index + 1;

			while End < Chars.len()
				&& (Chars[End].is_ascii_alphanumeric() || Chars[End] == '_')
			{
				End += 1;
			}

			let Name:String = Chars[Index + 1..End].iter().collect();

			match CaptureText(Captures, &Name) {
				Some(Text) => Out.push_str(&Text),

				None => {
					Out.push('$');

					Out.push_str(&Name);
				},
			}

			Index = End;

			continue;
		}

		Out.push('$');

		Index += 1;
	}

	Out
}

/// Expands the body of one `${...}` format reference.
fn ExpandBody(Captures:&regex::Captures, Body:&str) -> Option<String> {
	let (Key, Modifier) = match Body.split_once(':') {
		Some((Key, Modifier)) => (Key, Some(Modifier)),

		None => (Body, None),
	};

	let Value = CaptureText(Captures, Key);

	match Modifier {
		None => Some(Value.unwrap_or_default()),

		Some(Modifier) => {
			if let Some(Case) = Modifier.strip_prefix('/') {
				return Some(match Case {
					"upcase" => {
						Value
							.as_deref()
							.map(|Text| Text.to_uppercase())
							.unwrap_or_default()
					},

					"downcase" => {
						Value
							.as_deref()
							.map(|Text| Text.to_lowercase())
							.unwrap_or_default()
					},

					"capitalize" => {
						Value.as_deref().map(Capitalize).unwrap_or_default()
					},

					_ => Value.clone().unwrap_or_default(),
				});
			}

			match Modifier.chars().next() {
				Some('+') => {
					Some(if Value.is_some() {
						ExpandFormat(Captures, &Modifier[1..])
					} else {
						String::new()
					})
				},

				Some('-') => {
					Some(if Value.is_none() {
						ExpandFormat(Captures, &Modifier[1..])
					} else {
						String::new()
					})
				},

				Some('?') => {
					let (When, Otherwise) = SplitFirst(&Modifier[1..]);

					Some(ExpandFormat(
						Captures,
						if Value.is_some() { When } else { Otherwise },
					))
				},

				_ => Some(Value.unwrap_or_default()),
			}
		},
	}
}

/// Reads one capture by numeric index or named group.
fn CaptureText(Captures:&regex::Captures, Key:&str) -> Option<String> {
	if !Key.is_empty() && Key.chars().all(|Each| Each.is_ascii_digit()) {
		let Index = Key.parse::<usize>().ok()?;

		return Captures.get(Index).map(|Each| Each.as_str().to_string());
	}

	if Key.is_empty() {
		return None;
	}

	Captures.name(Key).map(|Each| Each.as_str().to_string())
}

/// Uppercases the first character and keeps the rest unchanged.
fn Capitalize(Text:&str) -> String {
	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => {
			let mut Out = First.to_uppercase().to_string();

			Out.push_str(Chars.as_str());

			Out
		},

		None => String::new(),
	}
}

/// Splits a conditional modifier body at its first top-level `:`.
fn SplitFirst(Text:&str) -> (&str, &str) {
	let mut Depth = 0usize;

	let mut Previous = '\0';

	for (Index, Char) in Text.char_indices() {
		if Previous == '$' && Char == '{' {
			Depth += 1;
		} else if Char == '}' && Depth > 0 {
			Depth -= 1;
		} else if Char == ':' && Depth == 0 {
			return (&Text[..Index], &Text[Index + 1..]);
		}

		Previous = Char;
	}

	(Text, "")
}

#[cfg(test)]
mod Test {
	/// Captures, case modifiers and escapes expand in the format string.
	#[test]
	fn Expands_Captures_And_Modifiers() {
		assert_eq!(super::Fn("foo.ts", r"(.*)\..+$", "$1", ""), "foo");

		assert_eq!(super::Fn("hello", "(.*)", "${1:/upcase}", ""), "HELLO");

		assert_eq!(super::Fn("HELLO", "(.*)", "${1:/downcase}", ""), "hello");

		assert_eq!(super::Fn("hello", "(.*)", "${1:/capitalize}", ""), "Hello");

		assert_eq!(super::Fn("abc", "b", "[$$]", ""), "a[$]c");

		assert_eq!(super::Fn("abc", "(b)", "[$1]", ""), "a[b]c");

		assert_eq!(super::Fn("abc", "(b)", "${1:+yes}", ""), "ayesc");

		assert_eq!(super::Fn("abc", "(z)?b", "${1:?yes:no}", ""), "anoc");

		assert_eq!(super::Fn("abc", "(b)", r"[$1]\n", ""), "a[b]\nc");
	}

	/// The g flag replaces every match; absent it replaces only the first.
	#[test]
	fn Honors_Global_And_Case_Flags() {
		assert_eq!(super::Fn("a b a", "a", "x", "g"), "x b x");

		assert_eq!(super::Fn("a b a", "a", "x", ""), "x b a");

		assert_eq!(super::Fn("A b a", "a", "x", "gi"), "x b x");

		assert_eq!(super::Fn("a\nb", "^b", "x", "m"), "a\nx");
	}

	/// An invalid regex leaves the value unchanged instead of failing.
	#[test]
	fn Invalid_Regex_Returns_Value() {
		assert_eq!(super::Fn("x.ts", "(", "$1", "g"), "x.ts");
	}
}
