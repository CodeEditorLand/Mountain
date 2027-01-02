//! # Protocol::Source::Literal::Fn: the literals of one file or directory.

/// The literals of one file or directory.
///
/// When `<Root>/<Relative>` is a directory, visits every `.rs` file under it
/// recursively in sorted path order; each row's `Source` is that file's path
/// relative to `Root`, and its `Owner` is the enclosing function or the file.
pub fn Fn(
	Root: &Path,

	Relative: &str,
) -> Result<Vec<SourceLiteral>, Vec<String>> {
	let Base = Root.join(Relative);

	let Directory = Base.is_dir();

	let Files = match Directory {
		true => Hosted::Walk::Files::Fn(&Base, Some("rs")),

		false => vec![Base],
	};

	let mut Out: Vec<SourceLiteral> = Vec::new();

	for Each in Files {
		let Parsed = crate::Track::Syntax::Read::Fn(&Each)?;

		let Source = match Directory {
			true => {
				Each.strip_prefix(Root)
					.map(|One| Spatial::Path::Slash::Fn(&One.to_string_lossy()))
					.unwrap_or_else(|_| {
						Spatial::Path::Slash::Fn(&Each.to_string_lossy())
					})
			},

			false => Relative.to_string(),
		};

		let mut Found =
			Collector { Out: Vec::new(), Owner: Source.clone(), Source };

		syn::visit::Visit::visit_file(&mut Found, &Parsed);

		Out.append(&mut Found.Out);
	}

	Ok(Out)
}

use std::path::Path;

use super::{
	Collector::Struct::LiteralCollectorRow as Collector,
	Struct::SourceLiteral,
};
