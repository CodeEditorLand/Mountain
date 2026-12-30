//! # MountainComposition::Fact::EffectClaims::Fn: Render the generated module from the typed store rows.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/EffectClaims.rs` from the typed
//!   `Store::Upstream::EffectClaim` rows of `At` (`Target/Knowledge.redb`).
//! - `MUST` emit every fact row in fact order as `(domain, method, kind)`
//!   through one shared `STRINGS` pool plus numeric `ROW_DOMAIN`/`ROW_METHOD`/
//!   `ROW_KIND` columns decoded by the const `Build_Rows` builder into `Rows`,
//!   and derive the `Claims` and `Kinds` slices from `Rows` through packed
//!   domain/index columns and const builders, keeping the `Matches`, `Claimed`
//!   and `Domain` lookups.
//! - Deterministic: the same rows yield identical text; no timestamps.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitEffectClaims` owns the path and write.
//! - The leading file comments are the header; the static lookup tail is one
//!   constant.

/// Render the generated module from the typed store rows.
///
/// # Errors
///
/// Returns a message naming the store when the rows cannot be read.
pub fn Fn(At:&Path) -> Result<String, String> {
	let Parsed = Store::Upstream::EffectClaim::Read(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Exact:BBTreeMap<&str, Vec<&str>> = BBTreeMap::new();

	let mut Kinds:BBTreeMap<&str, Vec<(&str, &str)>> = BBTreeMap::new();

	for Each in &Parsed {
		if Each.Kind == "Exact" {
			Exact
				.entry(Each.Domain.as_str())
				.or_default()
				.push(Each.Method.as_str());
		}

		Kinds
			.entry(Each.Domain.as_str())
			.or_default()
			.push((Each.Method.as_str(), Each.Kind.as_str()));
	}

	let mut Strings:Vec<&str> = Vec::new();

	let mut String_Index:BBTreeMap<&str, u16> = BBTreeMap::new();

	let mut Domain_Column:Vec<u16> = Vec::new();

	let mut Method_Column:Vec<u16> = Vec::new();

	let mut Kind_Column:Vec<u16> = Vec::new();

	for Each in &Parsed {
		Domain_Column.push(Intern(
			Each.Domain.as_str(),
			&mut Strings,
			&mut String_Index,
		));

		Method_Column.push(Intern(
			Each.Method.as_str(),
			&mut Strings,
			&mut String_Index,
		));

		Kind_Column.push(Intern(
			Each.Kind.as_str(),
			&mut Strings,
			&mut String_Index,
		));
	}

	let mut Out = String::new();

	Out.push_str("// Effect claims derived by Maintain Build Mountain from Rest's effectClaims fact.\n// Do not edit by hand.\n\n");

	Push_Strings(
		&mut Out,
		"Shared string pool for `Rows`, in first-occurrence order.",
		"STRINGS",
		&Strings,
	);

	Push_Column(
		&mut Out,
		"Row domain index into STRINGS.",
		"ROW_DOMAIN",
		&Domain_Column,
	);

	Push_Column(
		&mut Out,
		"Row method index into STRINGS.",
		"ROW_METHOD",
		&Method_Column,
	);

	Push_Column(
		&mut Out,
		"Row kind index into STRINGS.",
		"ROW_KIND",
		&Kind_Column,
	);

	let Row_Count = Parsed.len();

	let _ = write!(
		Out,
		"const fn Build_Rows() -> [(&'static str, &'static str, &'static str); {Row_Count}] {{\n    let mut Out:[(&'static str, &'static str, &'static str); {Row_Count}] = [(\"\", \"\", \"\"); {Row_Count}];\n\n    let mut Index = 0usize;\n\n    while Index < {Row_Count} {{\n        Out[Index] = (STRINGS[ROW_DOMAIN[Index] as usize], STRINGS[ROW_METHOD[Index] as usize], STRINGS[ROW_KIND[Index] as usize]);\n\n        Index += 1;\n    }}\n\n    Out\n}}\n\n"
	);

	Out.push_str("/// Every claim row: `(domain, method, kind)` with `kind` one of\n/// `Exact`, `Prefix`, `Suffix` or `Gate`.\npub const Rows: &[(&str, &str, &str)] = &Build_Rows();\n\n");

	let Exact_Domains:Vec<&str> = Exact.keys().copied().collect();

	let mut Exact_Start:Vec<u16> = vec![0];

	let mut Exact_Rows:Vec<u16> = Vec::new();

	for Domain in &Exact_Domains {
		for (Index, Each) in Parsed.iter().enumerate() {
			if Each.Domain == *Domain && Each.Kind == "Exact" {
				Exact_Rows.push(Index as u16);
			}
		}

		Exact_Start.push(Exact_Rows.len() as u16);
	}

	let Kind_Domains:Vec<&str> = Kinds.keys().copied().collect();

	let mut Kind_Start:Vec<u16> = vec![0];

	let mut Kind_Rows:Vec<u16> = Vec::new();

	for Domain in &Kind_Domains {
		for (Index, Each) in Parsed.iter().enumerate() {
			if Each.Domain == *Domain {
				Kind_Rows.push(Index as u16);
			}
		}

		Kind_Start.push(Kind_Rows.len() as u16);
	}

	Push_Strings(
		&mut Out,
		"Domains that claim at least one exact method.",
		"EXACT_DOMAINS",
		&Exact_Domains,
	);

	Push_Column(
		&mut Out,
		"Prefix offsets into EXACT_ROWS per exact domain.",
		"EXACT_START",
		&Exact_Start,
	);

	Push_Column(
		&mut Out,
		"Row indices of exact claims grouped by domain.",
		"EXACT_ROWS",
		&Exact_Rows,
	);

	let Exact_Count = Exact_Rows.len();

	let _ = write!(
		Out,
		"const fn Build_Exact() -> [&'static str; {Exact_Count}] {{\n    let mut Out:[&'static str; {Exact_Count}] = [\"\"; {Exact_Count}];\n\n    let mut Index = 0usize;\n\n    while Index < {Exact_Count} {{\n        Out[Index] = Rows[EXACT_ROWS[Index] as usize].1;\n\n        Index += 1;\n    }}\n\n    Out\n}}\n\n"
	);

	Out.push_str("/// Exact methods grouped by domain.\nconst EXACT_METHODS: &[&'static str] = &Build_Exact();\n\n");

	Push_Strings(
		&mut Out,
		"Domains that make at least one claim.",
		"KIND_DOMAINS",
		&Kind_Domains,
	);

	Push_Column(
		&mut Out,
		"Prefix offsets into KIND_ROWS per claim domain.",
		"KIND_START",
		&Kind_Start,
	);

	Push_Column(
		&mut Out,
		"Row indices of all claims grouped by domain.",
		"KIND_ROWS",
		&Kind_Rows,
	);

	let Kind_Count = Kind_Rows.len();

	let _ = write!(
		Out,
		"const fn Build_Kinds() -> [(&'static str, &'static str); {Kind_Count}] {{\n    let mut Out:[(&'static str, &'static str); {Kind_Count}] = [(\"\", \"\"); {Kind_Count}];\n\n    let mut Index = 0usize;\n\n    while Index < {Kind_Count} {{\n        let Row = Rows[KIND_ROWS[Index] as usize];\n\n        Out[Index] = (Row.1, Row.2);\n\n        Index += 1;\n    }}\n\n    Out\n}}\n\n"
	);

	Out.push_str("/// `(method, kind)` claims grouped by domain.\nconst KIND_ITEMS: &[(&'static str, &'static str)] = &Build_Kinds();\n\n");

	Out.push_str("/// The exact methods `Domain` claims.\npub fn Claims(Domain: &str) -> &'static [&'static str] {\n    let mut Index = 0usize;\n\n    while Index < EXACT_DOMAINS.len() {\n        if EXACT_DOMAINS[Index] == Domain {\n            return &EXACT_METHODS[EXACT_START[Index] as usize..EXACT_START[Index + 1] as usize];\n        }\n\n        Index += 1;\n    }\n\n    &[]\n}\n");

	Out.push_str("/// The `(method, kind)` claims `Domain` makes.\npub fn Kinds(Domain: &str) -> &'static [(&'static str, &'static str)] {\n    let mut Index = 0usize;\n\n    while Index < KIND_DOMAINS.len() {\n        if KIND_DOMAINS[Index] == Domain {\n            return &KIND_ITEMS[KIND_START[Index] as usize..KIND_START[Index + 1] as usize];\n        }\n\n        Index += 1;\n    }\n\n    &[]\n}\n");

	Out.push_str(Tail);

	Ok(Out)
}

/// Intern one string into the shared pool, returning its `u16` index.
fn Intern<'a>(
	Value:&'a str,
	Pool:&mut Vec<&'a str>,
	Index:&mut BBTreeMap<&'a str, u16>,
) -> u16 {
	if let Some(Existing) = Index.get(&Value) {
		return *Existing;
	}

	let At = Pool.len() as u16;

	Pool.push(Value);

	let _ = Index.insert(Value, At);

	At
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

/// Append one `&[u16]` column declaration, sixteen values per line.
fn Push_Column(Out:&mut String, Doc:&str, Name:&str, Values:&[u16]) {
	let _ = write!(Out, "/// {Doc}\nconst {Name}: &[u16] = &[\n");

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

/// The static kind-aware lookup tail over `Rows`, `Kinds` and `Claims`.
const Tail:&str = r##"/// Whether `Domain` claims `MethodName` under its claim kind.
pub fn Matches(Domain: &str, MethodName: &str) -> bool {
    Kinds(Domain)
        .iter()
        .any(|(Method, Kind)| match *Kind {
            "Exact" => *Method == MethodName,
            "Prefix" => MethodName.starts_with(Method),
            "Suffix" => MethodName.ends_with(Method),
            "Gate" => true,
            _ => false,
        })
}
/// Whether any domain claims `MethodName`.
pub fn Claimed(MethodName: &str) -> bool {
    Rows.iter()
        .any(|Row| {
            let (_, Method, Kind) = *Row;
            match Kind {
                "Exact" => Method == MethodName,
                "Prefix" => MethodName.starts_with(Method),
                "Suffix" => MethodName.ends_with(Method),
                "Gate" => true,
                _ => false,
            }
        })
}
/// The first domain whose claim accepts `MethodName`.
pub fn Domain(MethodName: &str) -> Option<&'static str> {
    Rows.iter()
        .find_map(|Row| {
            let (Domain, Method, Kind) = *Row;
            match Kind {
                "Exact" if Method == MethodName => Some(Domain),
                "Prefix" if MethodName.starts_with(Method) => Some(Domain),
                "Suffix" if MethodName.ends_with(Method) => Some(Domain),
                _ => None,
            }
        })
}
"##;

use std::{
	fmt::Write as _,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeMap;
use Compositional::Build::Build::Struct as Build;

use crate::{
	Fact::EffectClaims::{
		EmitEffectClaims::Fn as EmitEffectClaims,
		Facts::Const as Facts,
		File::Const as File,
		Require_Fact::Fn as Require_Fact,
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};
