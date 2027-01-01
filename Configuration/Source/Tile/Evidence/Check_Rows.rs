//! # LibraryMountain::Tile::Evidence::Check_Rows: evidence row validation

/// Checks one evidence row set; appends one message per unresolvable row.
#[cfg(feature = "Surface_Generated")]
pub(super) fn Fn(
	Label:&str,

	Rows:&[&'static str],

	MountainRoot:&std::path::Path,

	Out:&mut Vec<String>,
) {

	if Rows.is_empty() {
		Out.push(format!("{}: empty evidence", Label));

		return;
	}

	for Row in Rows {
		let mut Parts = Row.splitn(2, ':');

		let Path_Text = Parts.next().unwrap_or("");

		let Rest = Parts.next().unwrap_or("");

		let Line_Text:String =
			Rest.chars().take_while(|Item| Item.is_ascii_digit()).collect();

		if Path_Text.is_empty()

			|| !Path_Text.ends_with(".rs")

			|| Line_Text.is_empty()

		{
			Out.push(format!("{}: malformed evidence row: {}", Label, Row));

			continue;
		}

		let Path = MountainRoot.join(Path_Text);

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			Out.push(format!(
				"{}: missing evidence file: {}",

				Label, Path_Text
			));

			continue;
		};

		let Line:usize = Line_Text.parse().unwrap_or(0);

		let Count = Text.lines().count();

		if Line == 0 || Line > Count {
			Out.push(format!(
				"{}: evidence line {} out of range ({} lines): {}",

				Label, Line, Count, Path_Text
			));

			continue;
		}

		if Rest[Line_Text.len()..].trim().is_empty() {
			Out.push(format!(
				"{}: evidence row has no symbol description: {}",

				Label, Row
			));
		}
	}
}
