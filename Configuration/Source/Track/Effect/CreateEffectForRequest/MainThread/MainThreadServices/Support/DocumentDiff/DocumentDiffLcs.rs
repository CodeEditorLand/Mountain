//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::DocumentDiff::DocumentDiffLcs: bounded line LCS matcher

/// Matches line indices with a bounded LCS table. Returns `None` when the table
/// would exceed `MaxCells` or the optional `Deadline` passes, so the caller
/// falls back to the coarse prefix/suffix change with `quitEarly: true`.
pub(crate) fn Fn(
	Original: &[String],

	Modified: &[String],

	MaxCells: usize,

	Deadline: Option<std::time::Duration>,

	Clock: &dyn Hosted::Time::Clock::Clock,
) -> Option<Vec<(usize, usize)>> {
	let Rows = Original.len();

	let Columns = Modified.len();

	if Rows == 0 || Columns == 0 {
		return Some(Vec::new());
	}

	if Rows.saturating_mul(Columns) > MaxCells {
		return None;
	}

	let Width = Columns + 1;

	let mut Table = vec![0u32; (Rows + 1) * Width];

	for Row in (0..Rows).rev() {
		if Row % 64 == 0
			&& Deadline.is_some_and(|Deadline| Clock.Uptime() >= Deadline)
		{
			return None;
		}

		for Column in (0..Columns).rev() {
			if Column % 4096 == 0
				&& Deadline.is_some_and(|Deadline| Clock.Uptime() >= Deadline)
			{
				return None;
			}

			Table[Row * Width + Column] = if Original[Row] == Modified[Column] {
				Table[(Row + 1) * Width + Column + 1] + 1
			} else {
				Table[(Row + 1) * Width + Column]
					.max(Table[Row * Width + Column + 1])
			};
		}
	}

	let mut Pairs: Vec<(usize, usize)> = Vec::new();

	let mut Row = 0usize;

	let mut Column = 0usize;

	while Row < Rows && Column < Columns {
		if Original[Row] == Modified[Column] {
			Pairs.push((Row, Column));

			Row += 1;

			Column += 1;
		} else if Table[(Row + 1) * Width + Column]
			>= Table[Row * Width + Column + 1]
		{
			Row += 1;
		} else {
			Column += 1;
		}
	}

	Some(Pairs)
}

use Hosted::Time::Clock::Clock as _;
