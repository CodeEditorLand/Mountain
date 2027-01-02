//! # LibraryMountain::IPC::DevLog::Macro::Enabled: tag-gated dev log; the body is gated on the `DevLog` Cargo feature so a product/release build has no dev logging compiled in at all (the

/// Tag-gated dev log; the body is gated on the `DevLog` Cargo feature so a
/// product/release build has no dev logging compiled in at all (the build
/// script emits `DevLog` only when the Cargo profile is `debug`).
///
/// Under `Trace=short` it aliases the long Tauri app-data prefix to `$APP` and
/// collapses consecutive duplicates with a `(xN)` tail.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {

		if $crate::IPC::DevLog::IsEnabled::Fn($Tag) {

			let RawMessage = format!("{}", format_args!($($Argument)*));

			let TagUpper = $Tag.to_uppercase();

			if $crate::IPC::DevLog::IsShort::Fn() {

				let Aliased = $crate::IPC::DevLog::Path::AliasPath::Fn(&RawMessage);

				let Key = format!("{}:{}", TagUpper, Aliased);

				let ShouldPrint = {

					match $crate::IPC::DevLog::Dedup::DedupState::Const.lock() {
	Ok(mut State) => {

							if State.LastKey == Key {

								State.Count += 1;

								false
							} else {

								let PrevCount = State.Count;

								let HadPrev = !State.LastKey.is_empty();

								State.LastKey = Key;

								State.Count = 1;

								if HadPrev && PrevCount > 1 {

									let Tail = format!("  (x{})", PrevCount);

									::Hosted::BestEffort_Stderr!("{}\n", Tail);

									$crate::IPC::DevLog::Sink::WriteToFile::Fn(&Tail);
								}

								true
							}

	},

	Err(_) => {

							true

	}}
				};

				if ShouldPrint {

					let Formatted = format!("[DEV:{}] {}", TagUpper, Aliased);

					::Hosted::BestEffort_Stderr!("{}\n", Formatted);

					$crate::IPC::DevLog::Sink::WriteToFile::Fn(&Formatted);
				}
			} else {

				let Formatted = format!("[DEV:{}] {}", TagUpper, RawMessage);

				::Hosted::BestEffort_Stderr!("{}\n", Formatted);

				$crate::IPC::DevLog::Sink::WriteToFile::Fn(&Formatted);
			}
		}
	};
}
