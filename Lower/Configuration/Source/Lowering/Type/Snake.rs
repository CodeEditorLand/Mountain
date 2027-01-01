//! # Lowering::Type::Snake: the consumer's spelling of one projected name.

/// The consumer's spelling of one projected name.
///
/// The producer keeps the upstream spelling so a reader can find it in the
/// source; the conversion belongs here, once, rather than in every
/// projection.
pub(crate) fn Fn(Name: &str) -> String {
	let mut Out = String::with_capacity(Name.len() + 4);

	let mut Previous: Option<char> = None;

	for Each in Name.chars() {
		match Each.is_ascii_uppercase() {
			true => {
				match Previous {
					Some(Last) => {
						match Last.is_ascii_lowercase() || Last.is_ascii_digit()
						{
							true => Out.push('_'),

							false => {},
						}
					},

					None => {},
				}

				Out.push(Each.to_ascii_lowercase());
			},

			false => Out.push(Each),
		}

		Previous = Some(Each);
	}

	Out
}
