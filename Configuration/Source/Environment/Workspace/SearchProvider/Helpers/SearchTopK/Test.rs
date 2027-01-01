//! # LibraryMountain::Environment::Workspace::SearchProvider::Helpers::SearchTopK::Test: unit tests

/// Deterministic LCG for reproducible random orders without an external RNG.
fn Next(State:&mut u64) -> u64 {

	*State = State
		.wrapping_mul(6364136223846793005)
		.wrapping_add(1442695040888963407);

	*State >> 33
}

/// Offer one `(resource, matches)` event the same way the sink does: empty
/// match lists are skipped and duplicate resources append their matches.
fn OfferEvent(
	Selector:&mut Struct<Vec<u32>>,

	Resource:&str,

	Own:&[u32],
) -> Option<(String, Vec<u32>)> {

	if Own.is_empty() {
		return None;
	}

	Selector.Offer(Resource.to_string(), Own.to_vec(), |Existing, New| {
		Existing.extend(New);
	})
}

/// Offer one string-valued event, merging duplicates by concatenation.
fn OfferString(
	Selector:&mut Struct<String>,

	Key:&str,

	Value:&str,
) -> Option<(String, String)> {

	Selector.Offer(Key.to_string(), Value.to_string(), |Existing, New| {
		Existing.push_str(&New);
	})
}

/// Reference behavior of the default full-collect path: merge duplicate
/// resources by appending in completion order, stable-sort by resource, then
/// slice the requested page.
fn FullPage(
	Events:&[(String, Vec<u32>)],

	Offset:usize,

	MaxResults:usize,
) -> Vec<(String, Vec<u32>)> {

	let mut Files:Vec<(String, Vec<u32>)> = Vec::new();

	for (Resource, Own) in Events {
		if Own.is_empty() {
			continue;
		}

		if let Some(Existing) =
			Files.iter_mut().find(|(Key, _)| Key == Resource)

		{
			Existing.1.extend(Own.iter().copied());
		} else {
			Files.push((Resource.clone(), Own.clone()));
		}
	}

	Files.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Files.into_iter().skip(Offset).take(MaxResults).collect()
}

/// Bounded path: feed the same events through the top-K selector and slice
/// its sorted output exactly like the final page.
fn BoundedPage(
	Events:&[(String, Vec<u32>)],

	Offset:usize,

	MaxResults:usize,
) -> Vec<(String, Vec<u32>)> {

	let Capacity = PageCapacity(Offset, MaxResults);

	let mut Selector:HelpersSearchTopK<Vec<u32>> = HelpersSearchTopK::WithCapacity(Capacity);

	for (Resource, Own) in Events {
		let _ = OfferEvent(&mut Selector, Resource, Own);

		assert!(Selector.Len() <= Capacity);
	}

	Selector.IntoEntries().skip(Offset).take(MaxResults).collect()
}

/// Generate `Count` events over a small `Pool` of resource keys so duplicate
/// resources and empty match lists both occur.
fn RandomEvents(
	State:&mut u64,

	Count:usize,

	Pool:usize,
) -> Vec<(String, Vec<u32>)> {

	let mut Events = Vec::with_capacity(Count);

	for _ in 0..Count {
		let KeyIndex = (Next(State) as usize) % Pool.max(1);

		let MatchCount = (Next(State) as usize) % 4;

		let mut Own = Vec::with_capacity(MatchCount);

		for _ in 0..MatchCount {
			Own.push((Next(State) % 1000) as u32);
		}

		Events.push((format!("file:///workspace/{KeyIndex:03}.rs"), Own));
	}

	Events
}

#[test]
fn ParityAcrossRandomOrdersDuplicateKeysAndPaging() {

	let Seeds:&[u64] = &[0, 1, 2, 17, 123_456_789];

	let Offsets = [0usize, 1, 2, 5, 17, 64, 500];

	let Limits = [0usize, 1, 2, 3, 5, 10, 50, 500, usize::MAX];

	for &Seed in Seeds {
		let mut State = Seed.wrapping_add(0x9E37_79B9_7F4A_7C15);

		for Round in 0..80 {
			let Count = (Next(&mut State) as usize) % 90;

			let Pool = 1 + (Next(&mut State) as usize) % 35;

			let Events = RandomEvents(&mut State, Count, Pool);

			for &Offset in &Offsets {
				for &MaxResults in &Limits {
					let Expected = FullPage(&Events, Offset, MaxResults);

					assert_eq!(
						BoundedPage(&Events, Offset, MaxResults),

						Expected,

						"seed={Seed} round={Round} offset={Offset} \
						 max_results={MaxResults}"
					);
				}
			}
		}
	}
}

#[test]
fn OverflowingOffsetAndMaxResultsSaturate() {

	let Events = vec![
		("file:///a.rs".to_string(), vec![1]),

		("file:///b.rs".to_string(), vec![2]),

		("file:///c.rs".to_string(), vec![3]),

		("file:///a.rs".to_string(), vec![4]),
	];

	let Cases = [
		(usize::MAX, usize::MAX),

		(usize::MAX, 1),

		(usize::MAX - 1, 5),

		(usize::MAX - 2, 2),

		(0, usize::MAX),

		(1, usize::MAX),

		(usize::MAX / 2, usize::MAX / 2 + 5),
	];

	for &(Offset, MaxResults) in &Cases {
		assert_eq!(
			PageCapacity(Offset, MaxResults),

			if MaxResults == 0 { 0 } else { Offset.saturating_add(MaxResults) }
		);

		assert_eq!(
			BoundedPage(&Events, Offset, MaxResults),

			FullPage(&Events, Offset, MaxResults),

			"offset={Offset} max_results={MaxResults}"
		);
	}

	assert_eq!(PageCapacity(usize::MAX, 1), usize::MAX);

	assert_eq!(PageCapacity(usize::MAX - 1, 5), usize::MAX);

	assert_eq!(PageCapacity(5, 0), 0);

	assert_eq!(PageCapacity(usize::MAX, 0), 0);

	assert_eq!(PageCapacity(0, 10_000), 10_000);
}

#[test]
fn DefaultMaxResultsKeepsTenThousand() {

	let mut Events = Vec::new();

	for Index in (0..10_050u32).rev() {
		Events.push((format!("file:///{Index:05}.rs"), vec![Index]));
	}

	let MaxResults = 10_000usize;

	let Expected = FullPage(&Events, 0, MaxResults);

	let Actual = BoundedPage(&Events, 0, MaxResults);

	assert_eq!(Actual.len(), 10_000);

	assert_eq!(Actual, Expected);

	let Capacity = PageCapacity(0, MaxResults);

	let mut Selector:HelpersSearchTopK<Vec<u32>> = HelpersSearchTopK::WithCapacity(Capacity);

	for (Resource, Own) in &Events {
		let _ = OfferEvent(&mut Selector, Resource, Own);

		assert!(Selector.Len() <= Capacity);
	}

	assert_eq!(Selector.Len(), 10_000);
}

#[test]
fn ProgressEmitsOnlyNewRetainedEntries() {

	let mut Selector:HelpersSearchTopK<String> = HelpersSearchTopK::WithCapacity(3);

	for Key in ["b", "a", "c"] {
		let _ = OfferString(&mut Selector, Key, &format!("{Key}1"));
	}

	assert_eq!(
		Selector.TakeProgress(),

		vec!["a1".to_string(), "b1".to_string(), "c1".to_string()]
	);

	assert!(Selector.TakeProgress().is_empty());

	// Duplicate matches append to the retained entry, but the file was
	// already claimed and is not emitted again.
	assert!(OfferString(&mut Selector, "b", "b2").is_none());

	assert!(Selector.TakeProgress().is_empty());

	let Entries:Vec<(String, String)> = Selector.IntoEntries().collect();

	assert_eq!(
		Entries,

		vec![
			("a".to_string(), "a1".to_string()),

			("b".to_string(), "b1b2".to_string()),

			("c".to_string(), "c1".to_string()),
		]
	);
}

#[test]
fn ProgressEmitsNewSmallerKeyAfterTick() {

	let mut Selector:HelpersSearchTopK<String> = HelpersSearchTopK::WithCapacity(2);

	let _ = OfferString(&mut Selector, "m", "m1");

	let _ = OfferString(&mut Selector, "z", "z1");

	assert_eq!(
		Selector.TakeProgress(),

		vec!["m1".to_string(), "z1".to_string()]
	);

	// Evicts claimed `z`; `a` is a newly retained, unclaimed key.
	let _ = OfferString(&mut Selector, "a", "a1");

	assert_eq!(Selector.TakeProgress(), vec!["a1".to_string()]);

	assert!(Selector.TakeProgress().is_empty());

	// Evicts claimed `m`; `b` is the only new retained key.
	let _ = OfferString(&mut Selector, "b", "b1");

	assert_eq!(Selector.TakeProgress(), vec!["b1".to_string()]);

	assert!(Selector.TakeProgress().is_empty());

	let Entries:Vec<(String, String)> = Selector.IntoEntries().collect();

	assert_eq!(
		Entries,

		vec![
			("a".to_string(), "a1".to_string()),

			("b".to_string(), "b1".to_string()),
		]
	);
}

#[test]
fn EvictedBeforeClaimIsNeverEmitted() {

	let mut Selector:HelpersSearchTopK<String> = HelpersSearchTopK::WithCapacity(2);

	assert!(OfferString(&mut Selector, "z", "z1").is_none());

	assert!(OfferString(&mut Selector, "y", "y1").is_none());

	assert_eq!(
		OfferString(&mut Selector, "a", "a1"),

		Some(("z".to_string(), "z1".to_string()))
	);

	assert_eq!(
		OfferString(&mut Selector, "b", "b1"),

		Some(("y".to_string(), "y1".to_string()))
	);

	// `z` and `y` were evicted before any tick; the final flush only sees
	// the retained `a` and `b`.
	assert_eq!(
		Selector.TakeProgress(),

		vec!["a1".to_string(), "b1".to_string()]
	);

	assert!(Selector.TakeProgress().is_empty());

	let Entries:Vec<(String, String)> = Selector.IntoEntries().collect();

	assert_eq!(
		Entries,

		vec![
			("a".to_string(), "a1".to_string()),

			("b".to_string(), "b1".to_string()),
		]
	);
}

#[test]
fn EvictedKeyCannotReenterAndDuplicatesDrop() {

	let mut Selector:HelpersSearchTopK<Vec<u32>> = HelpersSearchTopK::WithCapacity(2);

	let _ = OfferEvent(&mut Selector, "file:///m.rs", &[1]);

	let _ = OfferEvent(&mut Selector, "file:///z.rs", &[2]);

	// Evicts `z`.
	let _ = OfferEvent(&mut Selector, "file:///a.rs", &[3]);

	// `z` is larger than the current largest retained key `m`, so the late
	// duplicate is dropped exactly like any other out-of-page resource.
	let _ = OfferEvent(&mut Selector, "file:///z.rs", &[4]);

	assert_eq!(Selector.TakeProgress(), vec![vec![3], vec![1]]);

	let Entries:Vec<(String, Vec<u32>)> = Selector.IntoEntries().collect();

	assert_eq!(
		Entries,

		vec![
			("file:///a.rs".to_string(), vec![3]),

			("file:///m.rs".to_string(), vec![1]),
		]
	);
}

#[test]
fn CapacityZeroDropsEverything() {

	let Capacity = PageCapacity(10, 0);

	assert_eq!(Capacity, 0);

	let mut Selector:HelpersSearchTopK<Vec<u32>> = HelpersSearchTopK::WithCapacity(Capacity);

	assert_eq!(Selector.Capacity(), 0);

	let _ = OfferEvent(&mut Selector, "file:///a.rs", &[1]);

	assert_eq!(Selector.Len(), 0);

	assert!(Selector.TakeProgress().is_empty());

	assert!(Selector.IntoEntries().next().is_none());
}

use super::{PageCapacity, HelpersSearchTopK};
