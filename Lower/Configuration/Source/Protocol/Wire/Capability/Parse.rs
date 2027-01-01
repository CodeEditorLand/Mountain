//! # Protocol::Wire::Capability::Parse: the registration methods the surface declares.

/// The registration methods the surface declares: `(method, provider type,
/// line)`.
pub(crate) fn Fn(Text:&str) -> Vec<(String, String, usize)> {

	let mut Out:Vec<(String, String, usize)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Line = Line.trim();

		let Marker = "provider: vscode.";

		let At = M!(Take_Some_Or(Line.find(Marker), Each, continue));

		let Head = match Line.find('(') {
			Some(Each) => &Line[..Each],

			None => continue,
		};

		let Method = match Head.split_whitespace().last() {
			Some(Each) => Each.to_string(),

			None => continue,
		};

		let Rest = &Line[At + Marker.len()..];

		let End = M!(Take_Some_Or(
			Rest.find(|Each:char| Each == ',' || Each == ')'),

			Each,

			Rest.len()
		));

		Out.push((Method, Rest[..End].to_string(), Index + 1));
	}

	Out
}
