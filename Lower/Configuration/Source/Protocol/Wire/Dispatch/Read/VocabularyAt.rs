//! # Protocol::Wire::Dispatch::Read::VocabularyAt: read the IPC module's string constants.

/// Read the `IPC` module's string constants from `Vocabulary.rs`.
pub(crate) fn Fn(Path:&Path) -> BBTreeMap<String, String> {

	let Ok(Source) = std::fs::read_to_string(Path) else {
		return BBTreeMap::new();
	};

	let Ok(File) = syn::parse_file(&Source) else {
		return BBTreeMap::new();
	};

	let mut Map = BBTreeMap::new();

	for Item in &File.items {
		let syn::Item::Mod(Module) = Item else {
			continue;
		};

		if Module.ident != "IPC" {
			continue;
		}

		let Some((_, Items)) = &Module.content else {
			continue;
		};

		for Each in Items {
			let syn::Item::Const(Constant) = Each else {
				continue;
			};

			let syn::Expr::Lit(Literal) = &*Constant.expr else {
				continue;
			};

			let syn::Lit::Str(Text) = &Literal.lit else {
				continue;
			};

			Map.insert(Constant.ident.to_string(), Text.value());
		}
	}

	Map
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
