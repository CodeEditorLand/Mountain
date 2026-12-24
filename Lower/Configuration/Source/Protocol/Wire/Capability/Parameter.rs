//! # Protocol::Wire::Capability::Parameter: the parameter names one surface method declares.

use std::path::Path;
use super::Surface::Const as SURFACE;

/// The parameter names one surface method declares.
///
/// The wire forwards a selector, a provider, the extension and an `options`
/// bag. A method that declares more than the first two therefore depends on the
/// extras travelling inside `options`, which is the extension host's business
/// and not something this derivation can establish.
///
/// # Errors
///
/// Returns a message naming the surface path when it cannot be read, or when
/// `Method` is not found on the surface.
pub fn Fn(
	Editor:&Path,

	Method:&str,
) -> Result<Vec<String>, Vec<String>> {
	let Path = Editor.join(SURFACE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let Marker = format!("{Method}(");

	for Line in Text.lines() {
		let At = match Line.find(Marker.as_str()) {
			Some(Each) => Each + Marker.len(),

			None => continue,
		};

		let Rest = &Line[At..];

		let End = M!(Take_Some_Or(Rest.find(')'), Each, Rest.len()));

		let mut Names:Vec<String> = Vec::new();

		let mut Depth = 0;

		let mut Current = String::new();

		for Each in Rest[..End].chars() {
			match Each {
				'<' => {
					Depth += 1;

					Current.push(Each);
				},

				'>' => {
					Depth -= 1;

					Current.push(Each);
				},

				',' => {
					match Depth {
						0 => {
							Names.push(Current.clone());

							Current.clear();
						},

						_ => Current.push(Each),
					}
				},

				_ => Current.push(Each),
			}
		}

		Names.push(Current);

		return Ok(Names
			.into_iter()
			.map(|Each| {
				let Each = Each.trim();

				match Each.find(':') {
					Some(At) => Each[..At].trim().to_string(),

					None => Each.to_string(),
				}
			})
			.filter(|Each| !Each.is_empty())
			.collect());
	}

	Err(vec![format!("`{Method}` is not on the surface")])
}
