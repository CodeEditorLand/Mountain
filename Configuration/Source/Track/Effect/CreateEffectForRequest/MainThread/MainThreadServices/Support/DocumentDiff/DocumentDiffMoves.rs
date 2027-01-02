//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::DocumentDiff::DocumentDiffMoves: exact moved-block detection
//!
//! ## Contract
//!
//! - `Fn(&[String], &[String], &[(usize, usize)], usize, Option<Duration>, &dyn
//!   Clock) -> (Vec<Value>, bool)`: finds exact contiguous line blocks that
//!   were deleted from one hunk and inserted into a different hunk of the
//!   matched line diff and returns `IDocumentDiffMoveDTO`-shaped rows `{
//!   originalRange, modifiedRange, changes }` plus whether the cell/time budget
//!   was exhausted.
//! - Each row's `changes` is `[]` because the moved block is byte-for-byte
//!   identical after the caller's whitespace normalisation; the ranges are
//!   1-based half-open `{ startLineNumber, startColumn: 1, endLineNumber,
//!   endColumn: 1 }` ranges like every other line range in the diff reply.
//! - Candidates are matched with a bounded longest-common-substring table,
//!   ordered by length (longest first, then original/modified start) and
//!   selected greedily so no two moves overlap on either side.
//!
//! ## Limits
//!
//! - Only exact moved blocks are reported: a moved block with edits inside it
//!   is left as an ordinary delete/insert change pair. Whitespace-only runs
//!   (blank lines) are ignored.
//! - A block that is both deleted and re-inserted inside the same replacement
//!   hunk is not a move (there is no second hunk to pair with).
//! - The budget is shared across every hunk pair; when it runs out the moves
//!   found so far are returned with `true` so the caller can set `quitEarly`.

/// Detects exact moved line blocks between different hunks of a matched diff.
pub(crate) fn Fn(
	Original: &[String],

	Modified: &[String],

	Pairs: &[(usize, usize)],

	MaxCells: usize,

	Deadline: Option<std::time::Duration>,

	Clock: &dyn Hosted::Time::Clock::Clock,
) -> (Vec<Value>, bool) {
	let Regions = Hunks::Fn(Pairs, Original.len(), Modified.len());

	let mut Candidates: Vec<Candidate> = Vec::new();

	let mut Spent = 0usize;

	for (FromIndex, From) in Regions.iter().enumerate() {
		if From.OriginalEnd <= From.OriginalStart {
			continue;
		}

		let Rows = From.OriginalEnd - From.OriginalStart;

		for (ToIndex, To) in Regions.iter().enumerate() {
			if FromIndex == ToIndex || To.ModifiedEnd <= To.ModifiedStart {
				continue;
			}

			let Columns = To.ModifiedEnd - To.ModifiedStart;

			let Cells = Rows.saturating_mul(Columns);

			if Cells > MaxCells.saturating_sub(Spent) {
				return (Build::Fn(Candidates), true);
			}

			Spent += Cells;

			let mut Previous = vec![0usize; Columns + 1];

			for Row in 0..Rows {
				if Row % 64 == 0
					&& Deadline
						.is_some_and(|Deadline| Clock.Uptime() >= Deadline)
				{
					return (Build::Fn(Candidates), true);
				}

				let mut Current = vec![0usize; Columns + 1];

				for Column in 0..Columns {
					if Original[From.OriginalStart + Row]
						!= Modified[To.ModifiedStart + Column]
					{
						continue;
					}

					let Length = Previous[Column] + 1;

					Current[Column + 1] = Length;

					if Row + 1 < Rows
						&& Column + 1 < Columns
						&& Original[From.OriginalStart + Row + 1]
							== Modified[To.ModifiedStart + Column + 1]
					{
						continue;
					}

					let OriginalStart = From.OriginalStart + Row + 1 - Length;

					let ModifiedStart = To.ModifiedStart + Column + 1 - Length;

					let Significant = Original
						[OriginalStart..OriginalStart + Length]
						.iter()
						.any(|Line| !Line.trim().is_empty());

					if Significant {
						Candidates.push(Candidate {
							Length,
							ModifiedStart,
							OriginalStart,
						});
					}
				}

				Previous = Current;
			}
		}
	}

	(Build::Fn(Candidates), false)
}

/// One replacement or insert/delete hunk between matched line pairs.
struct Hunk {
	OriginalStart: usize,

	OriginalEnd: usize,

	ModifiedStart: usize,

	ModifiedEnd: usize,
}

/// One exact moved block candidate.
struct Candidate {
	Length: usize,

	OriginalStart: usize,

	ModifiedStart: usize,
}

/// Splits the matched pairs into the hunks between them.
struct Hunks;

impl Hunks {
	fn Fn(
		Pairs: &[(usize, usize)],

		OriginalLen: usize,

		ModifiedLen: usize,
	) -> Vec<Hunk> {
		let mut Result: Vec<Hunk> = Vec::new();

		let mut OriginalStart = 0usize;

		let mut ModifiedStart = 0usize;

		for &(OriginalMatch, ModifiedMatch) in Pairs {
			if OriginalStart < OriginalMatch || ModifiedStart < ModifiedMatch {
				Result.push(Hunk {
					OriginalStart,
					OriginalEnd: OriginalMatch,
					ModifiedStart,
					ModifiedEnd: ModifiedMatch,
				});
			}

			OriginalStart = OriginalMatch + 1;

			ModifiedStart = ModifiedMatch + 1;
		}

		if OriginalStart < OriginalLen || ModifiedStart < ModifiedLen {
			Result.push(Hunk {
				OriginalStart,
				OriginalEnd: OriginalLen,
				ModifiedStart,
				ModifiedEnd: ModifiedLen,
			});
		}

		Result
	}
}

/// Selects non-overlapping candidates and renders the move rows.
struct Build;

impl Build {
	fn Fn(mut Candidates: Vec<Candidate>) -> Vec<Value> {
		Candidates.sort_by(|Left, Right| {
			Right
				.Length
				.cmp(&Left.Length)
				.then(Left.OriginalStart.cmp(&Right.OriginalStart))
				.then(Left.ModifiedStart.cmp(&Right.ModifiedStart))
		});

		let mut Selected: Vec<Candidate> = Vec::new();

		for Candidate in Candidates {
			let OriginalEnd = Candidate.OriginalStart + Candidate.Length;

			let ModifiedEnd = Candidate.ModifiedStart + Candidate.Length;

			let Overlaps = Selected.iter().any(|Existing| {
				RangesOverlap(
					Candidate.OriginalStart,
					OriginalEnd,
					Existing.OriginalStart,
					Existing.OriginalStart + Existing.Length,
				) || RangesOverlap(
					Candidate.ModifiedStart,
					ModifiedEnd,
					Existing.ModifiedStart,
					Existing.ModifiedStart + Existing.Length,
				)
			});

			if !Overlaps {
				Selected.push(Candidate);
			}
		}

		Selected.sort_by(|Left, Right| {
			Left.OriginalStart
				.cmp(&Right.OriginalStart)
				.then(Left.ModifiedStart.cmp(&Right.ModifiedStart))
		});

		Selected
			.into_iter()
			.map(|Move| {
				json!({
					"changes": [],
					"modifiedRange": LineRange(
						Move.ModifiedStart,

						Move.ModifiedStart + Move.Length,
					),
					"originalRange": LineRange(
						Move.OriginalStart,

						Move.OriginalStart + Move.Length,
					),
				})
			})
			.collect()
	}
}

/// Half-open `[Start, End)` line range in the reply's 1-based DTO shape.
fn LineRange(Start: usize, End: usize) -> Value {
	json!({
		"endColumn": 1,
		"endLineNumber": End + 1,
		"startColumn": 1,
		"startLineNumber": Start + 1,
	})
}

/// Whether two half-open line ranges share at least one line.
fn RangesOverlap(
	LeftStart: usize,

	LeftEnd: usize,

	RightStart: usize,

	RightEnd: usize,
) -> bool {
	LeftStart < RightEnd && RightStart < LeftEnd
}

#[cfg(test)]
mod Test {
	/// A block deleted at the top and re-inserted at the bottom is one move.
	#[test]
	fn Reports_Exact_Moved_Block() {
		let Original: Vec<String> =
			["a", "moved one", "moved two", "b", "c", "d", "e", "f"]
				.iter()
				.map(|Line| Line.to_string())
				.collect();

		let Modified: Vec<String> =
			["a", "b", "c", "d", "e", "f", "moved one", "moved two"]
				.iter()
				.map(|Line| Line.to_string())
				.collect();

		let Pairs = super::super::DocumentDiffLcs::Fn(
			&Original,
			&Modified,
			4_000_000,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		)
		.expect("LCS fits");

		let (Moves, Exhausted) = super::Fn(
			&Original,
			&Modified,
			&Pairs,
			4_000_000,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		);

		assert!(!Exhausted);

		assert_eq!(Moves.len(), 1);

		assert_eq!(Moves[0]["originalRange"]["startLineNumber"], 2);

		assert_eq!(Moves[0]["originalRange"]["endLineNumber"], 4);

		assert_eq!(Moves[0]["modifiedRange"]["startLineNumber"], 7);

		assert_eq!(Moves[0]["modifiedRange"]["endLineNumber"], 9);

		assert_eq!(Moves[0]["changes"], json!([]));
	}

	/// Replacing a line in place is a change, not a move.
	#[test]
	fn Replacement_Is_Not_A_Move() {
		let Original: Vec<String> =
			["a", "x", "b"].iter().map(|Line| Line.to_string()).collect();

		let Modified: Vec<String> =
			["a", "y", "b"].iter().map(|Line| Line.to_string()).collect();

		let Pairs = super::super::DocumentDiffLcs::Fn(
			&Original,
			&Modified,
			4_000_000,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		)
		.expect("LCS fits");

		let (Moves, Exhausted) = super::Fn(
			&Original,
			&Modified,
			&Pairs,
			4_000_000,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		);

		assert!(!Exhausted);

		assert!(Moves.is_empty());
	}

	/// Whitespace-only lines are not reported as moved code.
	#[test]
	fn Whitespace_Only_Run_Is_Ignored() {
		let Original: Vec<String> =
			["a", "", "b", "c"].iter().map(|Line| Line.to_string()).collect();

		let Modified: Vec<String> =
			["a", "b", "c", ""].iter().map(|Line| Line.to_string()).collect();

		let Pairs = super::super::DocumentDiffLcs::Fn(
			&Original,
			&Modified,
			4_000_000,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		)
		.expect("LCS fits");

		let (Moves, Exhausted) = super::Fn(
			&Original,
			&Modified,
			&Pairs,
			4_000_000,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		);

		assert!(!Exhausted);

		assert!(Moves.is_empty());
	}

	/// A zero cell budget reports exhaustion and no moves.
	#[test]
	fn Budget_Exhaustion_Is_Reported() {
		let Original: Vec<String> =
			["a", "moved", "b"].iter().map(|Line| Line.to_string()).collect();

		let Modified: Vec<String> =
			["a", "b", "moved"].iter().map(|Line| Line.to_string()).collect();

		let Pairs = super::super::DocumentDiffLcs::Fn(
			&Original,
			&Modified,
			4_000_000,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		)
		.expect("LCS fits");

		let (Moves, Exhausted) = super::Fn(
			&Original,
			&Modified,
			&Pairs,
			0,
			None,
			&Hosted::Time::System_Clock::System_Clock::New(),
		);

		assert!(Exhausted);

		assert!(Moves.is_empty());
	}

	use serde_json::json;
}

use serde_json::{Value, json};
use Hosted::Time::Clock::Clock as _;
