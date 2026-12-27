//! # LibraryMountain::Script: compiled-script include macro and JSON binding
//!
//! ## Contract
//!
//! - `Script!` includes one compiled script from `OUT_DIR/<Path>.js`; the
//!   build's `Scripts` phase compiles every `.ts`/`.cts` under
//!   `Configuration/Source` with OXC and stores the compact form, so the
//!   runtime never parses, transforms, or re-emits a script and no OXC or tsrs
//!   crate is linked into the runtime.
//! - `Bind(<Source>, <Values>) -> Result<String, String>` splices each JSON
//!   value (`serde_json::to_string`) into its placeholder identifier token.
//!   Only whole identifier tokens are matched, so a name that is a prefix or
//!   suffix of a longer identifier is left alone. A non-object `Values` or a
//!   value that is not serialisable is refused as `Err`.
//! - The only runtime callers are debug-only request scripts (the
//!   `debug_assertions` WebKit server and the `DebugREPL` feature); their
//!   placeholders appear exclusively in expression position and never inside
//!   string or comment text.
//!
//! ## Limits
//!
//! - Binding is textual, not syntactic: it is only correct for scripts whose
//!   placeholders are identifiers in expression position and never occur inside
//!   string or comment text. Scripts that need a value in any other position
//!   must be pre-bound at build time (see `Build/Scripts.rs`, which emits
//!   `OfflineScript.true.js` / `OfflineScript.false.js` through
//!   `Syntactic::TypeScript::Bind::Fn`).
//! - Binding is all-or-nothing per call: every provided value is serialised
//!   even when the script never references it.

/// Include one compiled script from `OUT_DIR/<Path>.js`.
macro_rules! Script {
	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}

/// Bind JSON values into the placeholder identifiers of one compiled script
/// by splicing literals at whole identifier tokens; no parser is involved.
pub fn Bind(Source:&str, Values:&serde_json::Value) -> Result<String, String> {
	let Some(Object) = Values.as_object() else {
		return Err(String::from("script bindings must be a JSON object"));
	};

	let mut Bindings:Vec<(&str, String)> = Vec::with_capacity(Object.len());

	for (Name, Value) in Object {
		let Literal = serde_json::to_string(Value).map_err(|Error| {
			format!("value for `{Name}` is not serialisable: {Error}")
		})?;

		Bindings.push((Name.as_str(), Literal));
	}

	let mut Out = String::with_capacity(Source.len());

	let mut Rest = Source;

	while !Rest.is_empty() {
		let mut Earliest:Option<(usize, usize)> = None;

		for (Index, (Name, _)) in Bindings.iter().enumerate() {
			let Some(At) = Find_Token(Rest, Name) else {
				continue;
			};

			match Earliest {
				Some((Best, _)) if Best <= At => {},

				_ => Earliest = Some((At, Index)),
			}
		}

		let Some((At, Index)) = Earliest else {
			Out.push_str(Rest);

			break;
		};

		let (Name, Literal) = &Bindings[Index];

		Out.push_str(&Rest[..At]);

		Out.push_str(Literal);

		Rest = &Rest[At + Name.len()..];
	}

	Ok(Out)
}

/// First occurrence of `Name` in `Text` that is a whole identifier token.
fn Find_Token(Text:&str, Name:&str) -> Option<usize> {
	if Name.is_empty() {
		return None;
	}

	let Bytes = Text.as_bytes();

	let mut From = 0;

	while let Some(Offset) = Text[From..].find(Name) {
		let At = From + Offset;

		let Whole = |Byte:Option<u8>| {
			!Byte.is_some_and(|Each| {
				Each.is_ascii_alphanumeric() || Each == b'_' || Each == b'$'
			})
		};

		let Before = At.checked_sub(1).map(|Index| Bytes[Index]);

		let After = Bytes.get(At + Name.len()).copied();

		if Whole(Before) && Whole(After) {
			return Some(At);
		}

		From = At + Name.len();
	}

	None
}
