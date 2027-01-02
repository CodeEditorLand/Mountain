//! # Protocol::Wire::Dispatch::Read::VocabularyAt: read the IPC module's string constants from the vocabulary tree

/// Read the `IPC` module's string constants from the `Vocabulary` module tree.
pub(crate) fn Fn(Path: &Path) -> BBTreeMap<String, String> {
	let Root = Path.with_extension("");

	let mut Map = BBTreeMap::new();

	Walk(&Root, &Root, &mut Map);

	Map
}

/// Collect the `Const` string literal of every IPC leaf below `At`.
fn Walk(Root: &Path, At: &Path, Map: &mut BBTreeMap<String, String>) {
	let Ok(Entries) = std::fs::read_dir(At) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Walk(Root, &Path, Map);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(Root) else {
			continue;
		};

		let Stem = Relative.with_extension("");

		let Segments: Vec<String> = Stem
			.components()
			.filter_map(|Each| {
				Each.as_os_str().to_str().map(str::to_string)
			})
			.collect();

		if Segments.len() < 2 || Segments[0] != "IPC" {
			continue;
		}

		let Key = Segments[1..].join("::");

		let Ok(Source) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Ok(File) = syn::parse_file(&Source) else {
			continue;
		};

		for Item in &File.items {
			let syn::Item::Const(Constant) = Item else {
				continue;
			};

			if Constant.ident != "Const" {
				continue;
			}

			let syn::Expr::Lit(Literal) = &*Constant.expr else {
				continue;
			};

			let syn::Lit::Str(Text) = &Literal.lit else {
				continue;
			};

			Map.insert(Key.clone(), Text.value());
		}
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
