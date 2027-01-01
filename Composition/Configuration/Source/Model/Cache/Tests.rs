use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, AtomicUsize, Ordering},
	time::Duration,
};

use super::*;

/// A unique scratch directory removed on drop.
struct Temp {

	Root:PathBuf,
}

impl Temp {

	/// Create an empty scratch directory for one test.
	fn New(Name:&str) -> Self {
		static NEXT:AtomicU64 = AtomicU64::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-model-cache-test-{}-{}-{Name}",

			std::process::id(),

			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		Self { Root }
	}

	/// Absolute path under the scratch root.
	fn Path(&self, Rel:&str) -> PathBuf { self.Root.join(Rel) }

	/// Write one file under the scratch root, creating parents.
	fn Write(&self, Rel:&str, Text:&str) -> PathBuf {
		let At = self.Path(Rel);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).expect("parents");
		}

		std::fs::write(&At, Text).expect("write scratch file");

		At
	}

	/// Create a minimal workspace whose source fingerprint is non-empty.
	fn Workspace(&self) -> PathBuf {
		let Workspace = self.Path("ws");

		self.Write("ws/Cargo.toml", "[workspace]\n");

		self.Write("ws/Cargo.lock", "version = 4\n");

		self.Write(
			"ws/Element/Maintain/Cargo.toml",

			"[package]\nname = \"Maintain\"\n",
		);

		self.Write(
			"ws/Substrate/Constructive/Source/Render.rs",

			"pub fn Render() -> &'static str { \"v1\" }\n",
		);

		self.Write(
			"ws/Element/Mountain/Composition/Configuration/Source/Model/Cache.rs",

			"// model cache\n",
		);

		Workspace
	}
}

impl Drop for Temp {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// Write one sealed family digest into a real store; the semantic store
/// fingerprint reads these metadata rows, never file size or mtime.
fn Set_Store_Digest(Knowledge:&Path, Tag:&str) {

	Store::Foundation::Family::Write_Metadata::Fn(
		Knowledge,

		"Metadata/conditions/digest",

		&serde_json::json!({ "Digest": Hosted::Digest::Bytes::Fn(Tag.as_bytes()) }),
	)
	.expect("write sealed family digest");
}

/// A complete fixture: cache context, real store file and output directories.
fn Fixture(Temp:&Temp) -> (Reactor::Context, PathBuf) {

	let Workspace = Temp.Workspace();

	let Generated = Temp.Path("generated");

	let Out = Temp.Path("out");

	std::fs::create_dir_all(&Generated).expect("generated");

	std::fs::create_dir_all(Out.join("Expanded")).expect("expanded");

	let Knowledge = Temp.Path("Knowledge.redb");

	Store::Lifecycle::Event::Write(&Knowledge, &[]).expect("create fact store");

	Set_Store_Digest(&Knowledge, "store-v1");

	(
		Reactor::Context {
			Dir:Temp.Path("cache"),

			Workspace,

			Generated,

			Expanded:Out.join("Expanded"),

			Limits:Reactor::Limits {
				Lock_Wait:Duration::from_millis(200),

				Max_Entries:64,

				..Reactor::Limits::default()
			},
		},

		Knowledge,
	)
}

/// The single output slot used by the synthetic model stage.
fn Slots() -> Vec<Slot> { vec![(Place::Generated, "Model.rs")] }

/// A synthetic model emitter that writes one file and adds two directives.
fn Execute<'a>(
	Calls:&'a AtomicUsize,

	Generated:&'a Path,

	Tag:&'static str,
) -> impl FnOnce(&mut Build) -> Result<usize, String> + 'a {

	move |Directives| {
		Calls.fetch_add(1, Ordering::SeqCst);

		Directives.Watch("Configuration/Source/Model/Input.rs");

		Directives.Warn("model fallback");

		std::fs::create_dir_all(Generated).map_err(|Each| Each.to_string())?;

		std::fs::write(Generated.join("Model.rs"), format!("// model {Tag}\n"))
			.map_err(|Each| Each.to_string())?;

		Ok(1)
	}
}

/// Run one model stage against a fresh directive record.
fn Once(
	Context:&Reactor::Context,

	Stage:&str,

	Knowledge:&Path,

	Slots:&[Slot],

	Extra:&str,

	Execute:impl FnOnce(&mut Build) -> Result<usize, String>,
) -> (Result<usize, String>, Build) {

	let mut Directives = Build::New();

	let Answer = Run_With(
		Context,

		Stage,

		Knowledge,

		Slots,

		Extra,

		&mut Directives,

		Execute,
	);

	(Answer, Directives)
}

/// The manager entry path of one stage in the fixture cache, when recorded.
fn Record_Path(Context:&Reactor::Context, Stage:&str) -> Option<PathBuf> {

	let Manager = Reactor::Manager_For(Context);

	Manager.Entries().into_iter().find_map(|Envelope| {
		if Envelope.Namespace == Reactor::NAMESPACE && Envelope.Name == Stage {
			Envelope.Key().ok().map(|Key| Context.Dir.join(Key.Relative_Path()))
		} else {
			None
		}
	})
}

/// The decoded record of one stage in the fixture cache, when recorded.
fn Read_Record(Context:&Reactor::Context, Stage:&str) -> Option<Reactor::Record> {

	let Manager = Reactor::Manager_For(Context);

	Manager.Entries().into_iter().find_map(|Envelope| {
		if Envelope.Namespace == Reactor::NAMESPACE && Envelope.Name == Stage {
			Reactor::Decode_Record(&Envelope)
		} else {
			None
		}
	})
}

/// The recorded digest of the `Model.rs` output row.
fn Output_Digest(Context:&Reactor::Context, Stage:&str) -> String {

	Read_Record(Context, Stage)
		.expect("record")
		.Outputs
		.into_iter()
		.find(|Each| Each.Name == "Model.rs")
		.expect("out row")
		.Digest
}

/// Sorted names of every file under the shared object directory.
fn Blob_Names(Context:&Reactor::Context) -> Vec<String> {

	let Ok(Entries) =
		std::fs::read_dir(Context.Dir.join(Hosted::Cache::Object::Directory))

	else {
		return Vec::new();
	};

	let mut Names:Vec<String> = Entries
		.flatten()
		.map(|Entry| Entry.file_name().to_string_lossy().to_string())
		.collect();

	Names.sort();

	Names
}

#[test]
fn Hit_Skips_Execute_Replays_Directives_And_Repairs() {

	let Temp = Temp::New("hit");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, First_Directives) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v1"),
	);

	assert_eq!(First, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		First_Directives.Rerun,

		vec!["Configuration/Source/Model/Input.rs"]
	);

	assert_eq!(First_Directives.Warning, vec!["model fallback"]);

	let Expected = b"// model v1\n".to_vec();

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		Expected
	);

	assert!(Record_Path(&Context, "model-test").is_some());

	let Digest = Output_Digest(&Context, "model-test");

	assert!(
		Hosted::Cache::Object::Path(&Context.Dir, &Digest)
			.expect("object path")
			.is_file()
	);

	assert!(
		!Context.Dir.join(Hosted::Cache::Manager::Lock_File).exists(),

		"the lock must be released after cache work"
	);

	let (Second, Second_Directives) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Second, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1, "hit must skip Execute");

	assert_eq!(Second_Directives, First_Directives);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		Expected
	);

	// A tampered output is repaired from the verified blob without Execute.
	std::fs::write(Context.Generated.join("Model.rs"), "tampered")
		.expect("tamper");

	let (Third, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Third, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("repaired"),

		Expected
	);

	// A deleted output is repaired from the same blob.
	std::fs::remove_file(Context.Generated.join("Model.rs")).expect("delete");

	let (Fourth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Fourth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("repaired"),

		Expected
	);
}

#[test]
fn Extra_Store_And_Corrupt_State_Miss() {

	let Temp = Temp::New("miss");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v1"),
	);

	assert_eq!(First, Ok(1));

	// A changed Model input fingerprint invalidates the record.
	let (Second, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v2"),
	);

	assert_eq!(Second, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 2, "extra change must miss");

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v2\n"
	);

	// A changed store invalidates the record.
	Set_Store_Digest(&Knowledge, "store-v2");

	let (Third, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v3"),
	);

	assert_eq!(Third, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 3, "store change must miss");

	// A corrupt record misses and is rewritten.
	let Record_At = Record_Path(&Context, "model-test").expect("record path");

	std::fs::write(&Record_At, b"not a cache entry").expect("corrupt");

	let (Fourth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v4"),
	);

	assert_eq!(Fourth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 4, "corrupt record must miss");

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v4\n"
	);

	// A missing blob plus a missing output cannot repair: Execute runs.
	let Digest = Output_Digest(&Context, "model-test");

	std::fs::remove_file(
		Hosted::Cache::Object::Path(&Context.Dir, &Digest).expect("object path"),
	)
	.expect("remove blob");

	std::fs::remove_file(Context.Generated.join("Model.rs"))
		.expect("remove output");

	let (Fifth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v5"),
	);

	assert_eq!(Fifth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 5, "missing blob must miss");

	// A tampered blob plus a missing output also misses.
	let Digest = Output_Digest(&Context, "model-test");

	std::fs::write(
		Hosted::Cache::Object::Path(&Context.Dir, &Digest).expect("object path"),

		"corrupt blob",
	)
	.expect("tamper blob");

	std::fs::remove_file(Context.Generated.join("Model.rs"))
		.expect("remove output");

	let (Sixth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v6"),
	);

	assert_eq!(Sixth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 6, "tampered blob must miss");

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v6\n"
	);
}

#[test]
fn Flagged_Fallback_Is_Not_Recorded() {

	let Temp = Temp::New("flagged");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	// A pre-existing output must not be captured by a non-emitting fallback.
	std::fs::write(Context.Generated.join("Model.rs"), "// existing\n")
		.expect("preexisting");

	for _ in 0..2 {
		let mut Directives = Build::New();

		assert_eq!(
			Run_With_Flagged(
				&Context,

				EDITOR_STAGE,

				&Knowledge,

				&Slots,

				"extra",

				&mut Directives,

				|Directives| {
					Calls.fetch_add(1, Ordering::SeqCst);

					Directives.Watch("Configuration/Source/Model/Input.rs");

					Ok((0, false))
				},
			),

			Ok(0)
		);
	}

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert!(Record_Path(&Context, EDITOR_STAGE).is_none());

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("Model.rs"))
			.expect("existing"),

		"// existing\n"
	);

	// An emitting run records.
	let mut Directives = Build::New();

	assert_eq!(
		Run_With_Flagged(
			&Context,

			EDITOR_STAGE,

			&Knowledge,

			&Slots,

			"extra",

			&mut Directives,

			|Directives| {
				Calls.fetch_add(1, Ordering::SeqCst);

				Directives.Watch("Configuration/Source/Model/Input.rs");

				std::fs::write(
					Context.Generated.join("Model.rs"),

					"// emitted\n",
				)
				.map_err(|Each| Each.to_string())?;

				Ok((0, true))
			},
		),

		Ok(0)
	);

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	assert!(Record_Path(&Context, EDITOR_STAGE).is_some());

	// The next run hits even though the closure would report non-cacheable.
	let mut Directives = Build::New();

	assert_eq!(
		Run_With_Flagged(
			&Context,

			EDITOR_STAGE,

			&Knowledge,

			&Slots,

			"extra",

			&mut Directives,

			|_| {
				Calls.fetch_add(1, Ordering::SeqCst);

				Ok((0, false))
			},
		),

		Ok(0)
	);

	assert_eq!(Calls.load(Ordering::SeqCst), 3, "hit skips the fallback");

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("Model.rs"))
			.expect("emitted"),

		"// emitted\n"
	);
}

#[test]
fn Contended_Lock_Still_Hits_And_Records_And_Stale_Lock_Is_Stolen() {

	let Temp = Temp::New("lock");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	std::fs::create_dir_all(&Context.Dir).expect("cache dir");

	let Lock_At = Context.Dir.join(Hosted::Cache::Manager::Lock_File);

	std::fs::write(&Lock_At, "other-process\n").expect("foreign lock");

	// A fresh foreign lock refuses collection but never blocks lock-free reads
	// or atomic entry publication.
	let mut Contended = Context.clone();

	Contended.Limits.Lock_Wait = Duration::from_millis(30);

	let (First, _) = Once(
		&Contended,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v1"),
	);

	assert_eq!(First, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		std::fs::read_to_string(&Lock_At).expect("foreign lock kept"),

		"other-process\n"
	);

	assert!(
		Record_Path(&Contended, "model-test").is_some(),

		"entry publication is lock-free"
	);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v1\n"
	);

	let (Second, _) = Once(
		&Contended,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Second, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1, "hits are lock-free");

	// A lock older than the stale threshold is stolen and released by collection.
	let mut Stale = Context.clone();

	Stale.Limits.Lock_Stale = Duration::ZERO;

	std::fs::write(&Lock_At, "stale-process\n").expect("stale lock");

	let (Third, _) = Once(
		&Stale,

		"model-other",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v2"),
	);

	assert_eq!(Third, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert!(Record_Path(&Stale, "model-other").is_some());

	assert!(!Lock_At.exists(), "stale lock replaced and then released");
}

#[test]
fn Collection_Evicts_Records_And_Unreferenced_Blobs() {

	let Temp = Temp::New("collect");

	let (mut Context, Knowledge) = Fixture(&Temp);

	Context.Limits.Temp_Grace = Duration::ZERO;

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	for Tag in ["a", "b", "c"] {
		let Stage = format!("model-{Tag}");

		let (Answer, _) = Once(
			&Context,

			&Stage,

			&Knowledge,

			&Slots,

			"extra",

			Execute(&Calls, &Context.Generated, Tag),
		);

		assert_eq!(Answer, Ok(1));
	}

	assert_eq!(Blob_Names(&Context).len(), 3);

	let Orphan = Hosted::Cache::Object::Path(&Context.Dir, &"a".repeat(64))
		.expect("object path");

	std::fs::write(&Orphan, "orphan blob").expect("orphan blob");

	// One record allowed: recording model-d evicts a, b and c plus their blobs.
	Context.Limits.Max_Entries = 1;

	let (Answer, _) = Once(
		&Context,

		"model-d",

		&Knowledge,

		&Slots,

		"extra",

		Execute(&Calls, &Context.Generated, "d"),
	);

	assert_eq!(Answer, Ok(1));

	assert!(!Orphan.exists(), "unreferenced blob must be pruned");

	for Stage in ["model-a", "model-b", "model-c"] {
		assert!(Record_Path(&Context, Stage).is_none(), "{Stage} evicted");
	}

	assert!(Record_Path(&Context, "model-d").is_some());

	assert_eq!(Blob_Names(&Context), vec![Output_Digest(&Context, "model-d")]);

	// A one-byte budget evicts every older record but keeps the current one.
	Context.Limits.Max_Entries = 64;

	Context.Limits.Max_Bytes = Some(1);

	let (Answer, _) = Once(
		&Context,

		"model-e",

		&Knowledge,

		&Slots,

		"extra",

		Execute(&Calls, &Context.Generated, "e"),
	);

	assert_eq!(Answer, Ok(1));

	assert!(Record_Path(&Context, "model-d").is_none());

	assert!(Record_Path(&Context, "model-e").is_some());

	assert_eq!(Blob_Names(&Context), vec![Output_Digest(&Context, "model-e")]);

	// A zero age limit evicts every older record and keeps the current one.
	Context.Limits.Max_Bytes = None;

	Context.Limits.Max_Age = Some(Duration::ZERO);

	let (Answer, _) = Once(
		&Context,

		"model-f",

		&Knowledge,

		&Slots,

		"extra",

		Execute(&Calls, &Context.Generated, "f"),
	);

	assert_eq!(Answer, Ok(1));

	assert!(Record_Path(&Context, "model-e").is_none());

	assert!(Record_Path(&Context, "model-f").is_some());

	assert_eq!(Blob_Names(&Context), vec![Output_Digest(&Context, "model-f")]);
}

#[test]
fn Concurrent_Runs_Keep_Records_And_Blobs_Valid() {

	let Temp = Temp::New("concurrent");

	let (mut Context, Knowledge) = Fixture(&Temp);

	Context.Limits.Lock_Wait = Duration::from_secs(2);

	let Context = std::sync::Arc::new(Context);

	let Calls = std::sync::Arc::new(AtomicUsize::new(0));

	let mut Handles = Vec::new();

	for Index in 0..4usize {
		let Context = Context.clone();

		let Knowledge = Knowledge.clone();

		let Calls = Calls.clone();

		Handles.push(std::thread::spawn(move || {
			let Stage = format!("model-concurrent-{Index}");

			let Output = format!("Model{Index}.rs");

			let OutputKey:&'static str =
				Box::leak(Output.clone().into_boxed_str());

			let Slots = vec![(Place::Generated, OutputKey)];

			for Round in 0..2 {
				let Generated = Context.Generated.clone();

				let mut Directives = Build::New();

				assert_eq!(
					Run_With(
						&Context,

						&Stage,

						&Knowledge,

						&Slots,

						"extra-concurrent",

						&mut Directives,

						|Directives| {
							Calls.fetch_add(1, Ordering::SeqCst);

							Directives
								.Watch("Configuration/Source/Model/Input.rs");

							std::fs::create_dir_all(&Generated)
								.map_err(|Each| Each.to_string())?;

							std::fs::write(
								Generated.join(&Output),

								format!(
									"// concurrent {Index} round {Round}\n"
								),
							)
							.map_err(|Each| Each.to_string())?;

							Ok(1)
						},
					),

					Ok(1)
				);
			}

			assert_eq!(
				std::fs::read(Context.Generated.join(&Output)).expect("output"),

				format!("// concurrent {Index} round 0\n").into_bytes(),

				"the second round must hit and keep round 0 bytes"
			);

			Stage
		}));
	}

	let Stages:Vec<String> = Handles
		.into_iter()
		.map(|Handle| Handle.join().expect("thread"))
		.collect();

	assert_eq!(
		Calls.load(Ordering::SeqCst),

		4,

		"one miss per thread; the second run hits"
	);

	for Stage in &Stages {
		assert!(Record_Path(&Context, Stage).is_some(), "{Stage} recorded");

		let Record = Read_Record(&Context, Stage).expect("record");

		assert_eq!(Record.Outputs.len(), 1);

		assert_eq!(Record.Outputs[0].Place, Place::Generated);
	}

	let Blobs = Blob_Names(&Context);

	assert_eq!(Blobs.len(), 4);

	for Name in Blobs {
		assert!(
			Name.len() == 64
				&& Name.bytes().all(|Each| {
					Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each)
				})
		);
	}

	assert!(!Context.Dir.join(Hosted::Cache::Manager::Lock_File).exists());
}

