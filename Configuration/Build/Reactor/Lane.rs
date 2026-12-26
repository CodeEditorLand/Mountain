//! # Build::Reactor::Lane: bounded parallel transpile lane

/// Transpile every stale unit on a bounded worker pool. Answers, per unit
/// index, the emitted JavaScript for stale units and `None` for fresh ones.
/// Errors are reported in sorted unit order so a failure is deterministic.
pub(super) fn Fn(
	Units:&[Unit],

	Stale:&[usize],

	Workers:usize,
) -> Result<Vec<Option<String>>, String> {

	let mut Outputs:Vec<Option<String>> = Units.iter().map(|_| None).collect();

	if Stale.is_empty() {
		return Ok(Outputs);
	}

	let Next = AtomicUsize::new(0);

	let Outcomes:Mutex<Vec<(usize, Result<String, String>)>> =
		Mutex::new(Vec::with_capacity(Stale.len()));

	std::thread::scope(|Scope| {
		for _ in 0..Workers.max(1) {
			Scope.spawn(|| {
				loop {
					let Position = Next.fetch_add(1, Ordering::Relaxed);

					let Some(&Index) = Stale.get(Position) else {
						break;
					};

					let Each = &Units[Index];

					let Outcome = Transpile::Source(&Each.Text, &Each.Path)
						.map_err(|Why| Why.to_string());

					Outcomes
						.lock()
						.unwrap_or_else(|Why| Why.into_inner())
						.push((Index, Outcome));
				}
			});
		}
	});

	let mut Outcomes =
		Outcomes.into_inner().unwrap_or_else(|Why| Why.into_inner());

	Outcomes.sort_by_key(|(Index, _)| *Index);

	for (Index, Outcome) in Outcomes {
		match Outcome {
			Ok(Text) => Outputs[Index] = Some(Text),

			Err(Why) => return Err(Why),
		}
	}

	Ok(Outputs)
}

use std::sync::{
	Mutex,
	atomic::{AtomicUsize, Ordering},
};

use super::{super::Transpile, Unit};
