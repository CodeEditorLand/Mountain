//! # MountainComposition::Fact::MainThreadOwnership::Fn: render the generated MainThread ownership lookup
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/MainThreadOwnership.rs` from the typed
//!   `Store::Derived::MainThreadProtocol` rows of `At`
//!   (`Target/Knowledge.redb`) as deterministic Rust text.
//! - `MUST` key every row by `Shape.Method`, `$method`, bare raw-contract name
//!   and wire name; a key that maps to two different ownership contracts is
//!   omitted so ambiguous bare names never silently choose a shape.
//! - `MUST` refuse a missing derived kind or a row without explicit `RawRelay`,
//!   `MountainForward`, `Guard` or `Origin`.
//! - `MUST` pack the sorted rows into a direct key array, small owner and
//!   side-effect pools, byte index columns and a flag column decoded by the
//!   const `Build_Rows` builder, keeping the exported `Rows`/`Row` API.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitMainThreadOwnership` owns the path and
//!   write.

/// Render the generated ownership lookup from the typed derived rows.
///
/// # Errors
///
/// Returns a message naming the store or row when the derived rows cannot be
/// read or lack explicit ownership fields.
pub fn Fn(At:&Path) -> Result<String, String> {
	let Derived = Store::Derived::Read::Fn(
		At,
		Store::Derived::Kind::Enum::MainThreadProtocol,
	)
	.map_err(|Each| format!("{}: {Each}", At.display()))?;

	if Derived.is_empty() {
		return Err(format!(
			"{}: no derived MainThreadProtocol rows; run Maintain Codegen MainThreadProtocol first",
			At.display()
		));
	}

	let mut Aliases:BBTreeMap<String, (String, bool, bool, String)> =
		BBTreeMap::new();

	let mut Ambiguous:BBTreeSet<String> = BBTreeSet::new();

	for Each in &Derived {
		let Shape = Text(Each, "Shape").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Shape", Each.Key)
		})?;

		let Method = Text(Each, "Method").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Method", Each.Key)
		})?;

		let Wire = Text(Each, "Wire").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Wire", Each.Key)
		})?;

		let Owner = Text(Each, "Owner").ok_or_else(|| {
			format!("derived MainThreadProtocol row {} lacks Owner", Each.Key)
		})?;

		let SideEffect = Text(Each, "SideEffect").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks SideEffect",
				Each.Key
			)
		})?;

		let Origin = Text(Each, "Origin").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks explicit Origin",
				Each.Key
			)
		})?;

		let _Guard = Text(Each, "Guard").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks explicit Guard",
				Each.Key
			)
		})?;

		let RawRelay = Flag(Each, "RawRelay").ok_or_else(|| {
			format!(
				"derived MainThreadProtocol row {} lacks explicit RawRelay",
				Each.Key
			)
		})?;

		let MountainForward =
			Flag(Each, "MountainForward").ok_or_else(|| {
				format!(
					"derived MainThreadProtocol row {} lacks explicit MountainForward",
					Each.Key
				)
			})?;

		if Shape.is_empty()
			|| Method.is_empty()
			|| Wire.is_empty()
			|| Owner.is_empty()
			|| SideEffect.is_empty()
			|| Origin.is_empty()
		{
			return Err(format!(
				"derived MainThreadProtocol row {} has an empty Shape, Method, Wire, Owner, SideEffect or Origin",
				Each.Key
			));
		}

		let Value = (Owner, RawRelay, MountainForward, SideEffect);

		Insert_Alias(
			&mut Aliases,
			&mut Ambiguous,
			format!("{Shape}.{Method}"),
			&Value,
		);

		Insert_Alias(&mut Aliases, &mut Ambiguous, Method.clone(), &Value);

		Insert_Alias(
			&mut Aliases,
			&mut Ambiguous,
			Method.strip_prefix('$').unwrap_or(&Method).to_string(),
			&Value,
		);

		Insert_Alias(&mut Aliases, &mut Ambiguous, Wire, &Value);
	}

	for Key in &Ambiguous {
		Aliases.remove(Key);
	}

	let Rows:Vec<(&str, &str, bool, bool, &str)> = Aliases
		.iter()
		.map(|(Key, (Owner, RawRelay, MountainForward, SideEffect))| {
			(
				Key.as_str(),
				Owner.as_str(),
				*RawRelay,
				*MountainForward,
				SideEffect.as_str(),
			)
		})
		.collect();

	let mut Owners:Vec<&str> = Vec::new();

	let mut SideEffects:Vec<&str> = Vec::new();

	let mut Owner_Index:Vec<u8> = Vec::new();

	let mut SideEffect_Index:Vec<u8> = Vec::new();

	let mut Flags:Vec<u8> = Vec::new();

	let mut Out = String::new();

	Out.push_str("// MainThread ownership rows derived by Maintain Build Mountain from the\n// typed Store::Derived::MainThreadProtocol rows.\n// Do not edit by hand.\n\n");

	Out.push_str(
		"/// Ownership lookup keys sorted by key.\nconst KEYS: &[&str] = &[\n",
	);

	for Row in &Rows {
		let _ = write!(Out, "    {:?},\n", Row.0);
	}

	Out.push_str("];\n\n");

	for Row in &Rows {
		let Owner = match Owners.iter().position(|Each| *Each == Row.1) {
			Some(Index) => Index,

			None => {
				Owners.push(Row.1);

				Owners.len() - 1
			},
		};

		Owner_Index.push(Owner as u8);

		let SideEffect =
			match SideEffects.iter().position(|Each| *Each == Row.4) {
				Some(Index) => Index,

				None => {
					SideEffects.push(Row.4);

					SideEffects.len() - 1
				},
			};

		SideEffect_Index.push(SideEffect as u8);

		let mut Flag = 0u8;

		if Row.2 {
			Flag |= 1;
		}

		if Row.3 {
			Flag |= 2;
		}

		Flags.push(Flag);
	}

	Push_Strings(&mut Out, "Shared ownership owner names.", "OWNERS", &Owners);

	Push_Column(
		&mut Out,
		"Row index into the owner pool.",
		"OWNER_INDEX",
		&Owner_Index,
	);

	Push_Strings(
		&mut Out,
		"Shared side-effect names.",
		"SIDE_EFFECTS",
		&SideEffects,
	);

	Push_Column(
		&mut Out,
		"Row index into the side-effect pool.",
		"SIDE_EFFECT_INDEX",
		&SideEffect_Index,
	);

	Push_Column(
		&mut Out,
		"Packed raw-relay and mountain-forward flags per row.",
		"FLAGS",
		&Flags,
	);

	let Count = Rows.len();

	let _ = write!(
		Out,
		"const fn Build_Rows() -> [(&'static str, &'static str, bool, bool, &'static str); {Count}] {{\n    let mut Out:[(&'static str, &'static str, bool, bool, &'static str); {Count}] = [(\"\", \"\", false, false, \"\"); {Count}];\n\n    let mut Index = 0usize;\n\n    while Index < {Count} {{\n        Out[Index] = (KEYS[Index], OWNERS[OWNER_INDEX[Index] as usize], FLAGS[Index] & 1 != 0, FLAGS[Index] & 2 != 0, SIDE_EFFECTS[SIDE_EFFECT_INDEX[Index] as usize]);\n\n        Index += 1;\n    }}\n\n    Out\n}}\n\n"
	);

	Out.push_str("/// Every ownership lookup row: `(key, owner, raw_relay,\n/// mountain_forward, side_effect)` sorted by key.\npub const Rows: &[(&str, &str, bool, bool, &str)] = &Build_Rows();\n\n");

	Out.push_str(Tail);

	Ok(Out)
}

/// Append one `&[&str]` declaration on one line.
fn Push_Strings(Out:&mut String, Doc:&str, Name:&str, Values:&[&str]) {
	let _ = write!(Out, "/// {Doc}\nconst {Name}: &[&str] = &[");

	for (Index, Each) in Values.iter().enumerate() {
		if Index > 0 {
			let _ = write!(Out, ", ");
		}

		let _ = write!(Out, "{Each:?}");
	}

	Out.push_str("];\n\n");
}

/// Append one `&[u8]` column declaration, sixteen values per line.
fn Push_Column(Out:&mut String, Doc:&str, Name:&str, Values:&[u8]) {
	let _ = write!(Out, "/// {Doc}\nconst {Name}: &[u8] = &[\n");

	for Chunk in Values.chunks(16) {
		let _ = write!(Out, "    ");

		for (Index, Each) in Chunk.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Out, ", ");
			}

			let _ = write!(Out, "{Each}");
		}

		Out.push_str(",\n");
	}

	Out.push_str("];\n\n");
}

fn Insert_Alias(
	Aliases:&mut BBTreeMap<String, (String, bool, bool, String)>,

	Ambiguous:&mut BBTreeSet<String>,

	Key:String,

	Value:&(String, bool, bool, String),
) {
	if Key.is_empty() {
		return;
	}

	match Aliases.get(&Key) {
		Some(Existing) if Existing != Value => {
			Ambiguous.insert(Key);
		},

		Some(_) => {},

		None => {
			Aliases.insert(Key, Value.clone());
		},
	}
}

fn Text(Row:&Store::Derived::Row::Type, Name:&str) -> Option<String> {
	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::Enum::Text(Value) => Some(Value.clone()),

			_ => None,
		}
	})
}

fn Flag(Row:&Store::Derived::Row::Type, Name:&str) -> Option<bool> {
	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::Enum::Flag(Value) => Some(*Value),

			_ => None,
		}
	})
}

/// The static lookup tail over the generated `Rows` table.
const Tail:&str = r##"/// Look up the generated MainThread ownership contract by wire
/// method (`Shape.Method`, `$method`, bare method or wire name).
pub fn Row(Method: &str) -> Option<(&'static str, bool, bool, &'static str)> {
    Rows
        .binary_search_by(|Each| Each.0.cmp(Method))
        .ok()
        .map(|Index| (Rows[Index].1, Rows[Index].2, Rows[Index].3, Rows[Index].4))
}
"##;

use std::{fmt::Write as _, path::Path};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
