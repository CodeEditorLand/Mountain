//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SpawnCocoonIOForwarders: Cocoon IO forwarders
//!
//! ## Contract
//!
//! - `Fn(Process: &mut tokio::process::Child)`: takes the stdout and stderr
//!   pipes and spawns async tasks forwarding lines to `dev_log!`; tagged stdout
//!   lines use their tag (`bootstrap-stage`, `ext-activate`, `config-prime`,
//!   `breaker`), benign stderr lines and stack frames use
//!   `cocoon-stderr-verbose`, and other stderr lines log a warning.
//! - `MUST` consume the pipes with `take()` so the forwarders own the child's
//!   IO.
//! - Refuses missing pipes by logging a warning (mechanism: `match`); EOF or
//!   read errors end the task after logging (mechanism: `break`).
//!
//! ## Limits
//!
//! - Does not persist lines or re-emit them elsewhere.
//! - Tagging applies to stdout only; stderr classification is substring-based.
//! - Does not guarantee ordering between stdout and stderr tasks.

/// Spawns background tasks that forward Cocoon stdout and stderr to the dev
/// log.
pub(crate) fn Fn(Process:&mut tokio::process::Child) {

	dev_log!(
		"cocoon",

		"[CocoonIO] Spawning IO forwarder tasks (stdout={}, stderr={})",

		Process.stdout.is_some(),

		Process.stderr.is_some()
	);

	match Process.stdout.take() {
		Some(Stdout) => {
			tauri::async_runtime::spawn(async move {
				let mut Lines = BufReader::new(Stdout).lines();

				loop {
					match Lines.next_line().await {
						Ok(Some(Line)) => {
							match ExtractDevTag(&Line) {
								Some(Tag) => {
									match Tag.as_str() {
										"bootstrap-stage" => {
											dev_log!(
												"bootstrap-stage",

												"[Cocoon stdout] {}",

												Line
											)
										},
										"ext-activate" => {
											dev_log!(
												"ext-activate",

												"[Cocoon stdout] {}",

												Line
											)
										},
										"config-prime" => {
											dev_log!(
												"config-prime",

												"[Cocoon stdout] {}",

												Line
											)
										},
										"breaker" => {
											dev_log!(
												"breaker",

												"[Cocoon stdout] {}",

												Line
											)
										},
										_ => {
											dev_log!(
												"cocoon",

												"[Cocoon stdout] {}",

												Line
											)
										},
									}
								},

								None => {
									dev_log!(
										"cocoon",

										"[Cocoon stdout] {}",

										Line
									);
								},
							}
						},
						Ok(None) => {
							dev_log!(
								"cocoon",

								"[CocoonIO] stdout pipe closed (EOF)"
							);

							break;
						},
						Err(Error) => {
							dev_log!(
								"cocoon",

								"warn: [CocoonIO] stdout read error: {}",

								Error
							);

							break;
						},
					}
				}
			});
		},

		None => {
			dev_log!(
				"cocoon",

				"warn: [CocoonIO] stdout pipe not available (Stdio::piped() \
				 not set?)"
			);
		},
	}

	match Process.stderr.take() {
		Some(Stderr) => {
			tauri::async_runtime::spawn(async move {
				let mut Lines = BufReader::new(Stderr).lines();

				let mut SuppressStack = false;

				loop {
					match Lines.next_line().await {
						Ok(Some(Line)) => {
							let T = Line.trim_start();

							if SuppressStack
								&& (T.starts_with("at ")
									|| T.starts_with("code: '")
									|| T == "}"
									|| T.is_empty())

							{
								dev_log!(
									"cocoon-stderr-verbose",

									"[Cocoon stderr] {}",

									Line
								);

								continue;
							}

							SuppressStack = false;

							let Benign = Line.contains(": is already signed")

								|| Line
									.contains(": replacing existing signature")

								|| Line.contains("DeprecationWarning:")

								|| Line.contains("--trace-deprecation")

								|| Line.contains("--trace-warnings");

							let BenignHead = Line
								.contains("EntryNotFound (FileSystemError):")

								|| Line.contains(
									"FileNotFound (FileSystemError):",
								)

								|| Line
									.contains("[LandFix:UnhandledRejection]")

								|| Line.starts_with(
									"[Patcher] unhandledRejection:",
								)

								|| Line.starts_with(
									"[Patcher] uncaughtException:",
								);

							if BenignHead {
								SuppressStack = true;
							}

							if Benign || BenignHead {
								dev_log!(
									"cocoon-stderr-verbose",

									"[Cocoon stderr] {}",

									Line
								);
							} else {
								dev_log!(
									"cocoon",

									"warn: [Cocoon stderr] {}",

									Line
								);
							}
						},
						Ok(None) => {
							dev_log!(
								"cocoon",

								"[CocoonIO] stderr pipe closed (EOF)"
							);

							break;
						},
						Err(Error) => {
							dev_log!(
								"cocoon",

								"warn: [CocoonIO] stderr read error: {}",

								Error
							);

							break;
						},
					}
				}
			});
		},

		None => {
			dev_log!("cocoon", "warn: [CocoonIO] stderr pipe not available");
		},
	}
}

use tokio::io::{AsyncBufReadExt, BufReader};

use crate::{ProcessManagement::ExtractDevTag::Fn as ExtractDevTag, dev_log};
