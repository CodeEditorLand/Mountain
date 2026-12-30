//! # MountainComposition::Pipeline::Run: The pipeline body, run from the Mountain root.
//!
//! ## Contract
//!
//! - Runs the fixed stage sequence in order and returns its first error.
//! - With `LAND_REACTOR_BUILD=1`, times every stage and prints one stderr
//!   summary (`[land-reactor-build] ...`) when the pipeline finishes or returns
//!   early; default builds only run a boolean check per stage.
//! - `MUST` keep `Fact::Ensure` first and emit `Fact::EffectClaims` before
//!   `Model::Track`, because the Track derivation reads the generated
//!   `Generated/Rest/EffectClaims.rs` table before it can emit `TrackModel.rs`;
//!   the timer wraps each call and returns its answer unchanged (mechanism: the
//!   fixed call order below and `Timed`).

/// The pipeline body, run from the Mountain root.
pub(crate) fn Fn(IsDev:bool) -> Result<(), Box<dyn std::error::Error>> {
	let mut Trace = Trace::Start();

	if Hosted::Environment::Read::String("CARGO_FEATURE_SURFACE_GENERATED")
		.is_some()
	{
		let Surface = std::env::current_dir()?
			.join("Configuration")
			.join("Generated")
			.join("Surface");

		if Surface.exists() {
			println!("cargo:rerun-if-changed={}", Surface.display());
		}
	}

	let mut Directives = Build::New();

	let CurrentDir = std::env::current_dir()?;

	// Facts first: verify the Rest fact snapshot against the current upstream
	// source and regenerate stale facts through the existing Rest generator
	// before any emitter reads them. The refreshed bytes then feed every
	// fact-derived table below. A missing Rest binary or a failed regeneration
	// refuses the build with the exact instruction.
	Timed(&mut Trace, "Fact::Ensure", || {
		::Runtime::Root::Fn::Fn()
			.map_err(|Why| -> Box<dyn std::error::Error> {
				Why.to_string().into()
			})
			.and_then(|Root| {
				::Generator::Facts::Ensure::Auto(&Root)
					.map(|_| ())
					.map_err(|Why| -> Box<dyn std::error::Error> { Why.into() })
			})
	})?;

	Timed(&mut Trace, "Identity", || {
		Identity::Emit::Fn(&mut Directives, &CurrentDir)
	})?;

	let (Environment, Discovered) =
		Timed(&mut Trace, "Environment::Resolve", || {
			Compositional::Environment::Resolve::Resolve::Fn(&mut Directives)
		})?;

	Timed(&mut Trace, "Environment::Prewarm", || {
		PrewarmEnvironment(&mut Directives, &Environment, &Discovered)
	})?;

	Timed(&mut Trace, "Model::Editor", || EmitEditorModel(&mut Directives))?;

	Timed(&mut Trace, "Fact::EffectClaims", || {
		EmitEffectClaims(&mut Directives)
	})?;

	Timed(&mut Trace, "Model::Track", || EmitTrackModel(&mut Directives))?;

	Timed(&mut Trace, "Config::CfgFlags", || EmitCfgFlags(&mut Directives))?;

	Timed(&mut Trace, "Fact::Agent", || EmitAgentDirectories(&mut Directives))?;

	Timed(&mut Trace, "Fact::Constants", || EmitConstants(&mut Directives))?;

	Timed(&mut Trace, "Fact::TauriConfig", || {
		EmitTauriConfig(&mut Directives)
	})?;

	Timed(&mut Trace, "Fact::Lifecycle", || EmitLifecycle(&mut Directives))?;

	Timed(&mut Trace, "Fact::MainThreadOwnership", || {
		EmitMainThreadOwnership(&mut Directives)
	})?;

	Timed(&mut Trace, "Registry::SettleExpanded", || {
		SettleExpandedRegistries(&mut Directives)
	})?;

	Timed(&mut Trace, "Registry::Settle", || {
		SettleRegistries(&mut Directives)
	})?;

	// Commands.rs comes from the current fact tree, not from the optional
	// legacy store: run after the legacy settlement so the fact-derived table
	// is the final writer.
	Timed(&mut Trace, "Fact::Commands", || EmitCommands(&mut Directives))?;

	Timed(&mut Trace, "Verify::ProtocolAuthority", || {
		VerifyProtocolAuthority(&mut Directives)
	})?;

	Timed(&mut Trace, "Verify::ChannelMirror", || {
		VerifyChannelMirror(&mut Directives)
	})?;

	Timed(&mut Trace, "Verify::Claims", || VerifyClaims())?;

	Timed(&mut Trace, "Tauri::Configure", || {
		Configure_Tauri(&mut Directives, &Environment, IsDev)
	})?;

	Timed(&mut Trace, "Directives::WatchProto", || {
		Directives.Watch_Existing("Proto/Vine.proto");
	});

	Timed(&mut Trace, "Environment::EmitTiers", || {
		Compositional::Environment::Emit::Emit_Tiers::Fn(
			&mut Directives,
			&Environment,
			&Compositional::Environment::Manifest::Declared_Features::Fn(
				std::path::Path::new("Cargo.toml"),
			),
		);
	});

	Timed(&mut Trace, "Environment::RouteFeatures", || {
		Emit_Route_Features(&mut Directives, &Environment)
	})?;

	// Dev logging is a debug-profile capability: a product/release build has
	// no `dev_log!` body compiled in at all (feature-gated, not runtime-gated).
	Timed(&mut Trace, "Directives::ProfileCfg", || {
		Directives.Watch_Env("PROFILE");

		if !crate::DevLog_Active()
			&& Hosted::Environment::Read::String("PROFILE").as_deref()
				== Some("debug")
		{
			Directives.Cfg_Value("feature", "DevLog");
		}
	});

	Timed(&mut Trace, "Environment::EmitProfile", || {
		Compositional::Environment::Emit::Emit_Profile::Fn(
			&mut Directives,
			&Environment,
		);
	});

	Timed(&mut Trace, "Environment::EmitTelemetry", || {
		Compositional::Environment::Emit::Emit_Telemetry::Fn(
			&mut Directives,
			&Environment,
		);
	});

	Timed(&mut Trace, "Directives::Emit", || Directives.Emit())?;

	Timed(&mut Trace, "Extensions::Manifest", || {
		Ensure_Extensions_Manifest();
	});

	Trace.Print();

	Ok(())
}

/// Per-stage timer for the Mountain pipeline; silent unless
/// `LAND_REACTOR_BUILD=1`.
struct Trace {
	/// Whether recording and printing are enabled.
	Enabled:bool,

	/// Monotonic clock every stage span and the total read.
	Clock:Arc<dyn Hosted::Time::Clock>,

	/// Uptime when the pipeline started, for the total and the share column.
	Start:Duration,

	/// Recorded `(stage, milliseconds)` rows in execution order.
	Rows:Vec<(&'static str, f64)>,

	/// Whether the summary has already been printed.
	Printed:bool,
}

impl Trace {
	/// Start a trace; enabled by default, `LAND_REACTOR_BUILD=0` disables it.
	fn Start() -> Self {
		Self::With_Clock(Arc::new(Hosted::Time::System_Clock::New()))
	}

	/// Start a trace over an injected clock.
	fn With_Clock(Clock:Arc<dyn Hosted::Time::Clock>) -> Self {
		let Start = Clock.Uptime();

		Self {
			Enabled:!Hosted::Environment::Read::String("LAND_REACTOR_BUILD")
				.is_some_and(|Value| {
					matches!(
						Value.trim().to_ascii_lowercase().as_str(),
						"0" | "false" | "off" | "no" | "disabled"
					)
				}),

			Clock,

			Start,

			Rows:Vec::new(),

			Printed:false,
		}
	}

	/// Record one stage's elapsed time.
	fn Record(&mut self, Name:&'static str, Elapsed:Duration) {
		if self.Enabled {
			self.Rows.push((Name, Elapsed.as_secs_f64() * 1000.0));
		}
	}

	/// Print the stderr summary once when enabled; cache or terminal failures
	/// never fail the build.
	fn Print(&mut self) {
		if !self.Enabled || self.Printed {
			return;
		}

		self.Printed = true;

		let Total =
			self.Clock.Uptime().saturating_sub(self.Start).as_secs_f64()
				* 1000.0;

		let Width = self
			.Rows
			.iter()
			.map(|(Name, _)| Name.len())
			.max()
			.unwrap_or(5)
			.max(5);

		let mut Text = String::from(
			"[land-reactor-build] Mountain pipeline stage timings (ms):\n",
		);

		for (Name, Millis) in &self.Rows {
			let Share = if Total > 0.0 { Millis / Total * 100.0 } else { 0.0 };

			let _ = writeln!(
				Text,
				"[land-reactor-build]   {Name:<Width$} {Millis:>9.2} {Share:>6.1}%"
			);
		}

		let _ = writeln!(
			Text,
			"[land-reactor-build]   {:<Width$} {Total:>9.2} 100.0%",
			"total"
		);

		Hosted::BestEffort_Stderr!("{}", Text);
	}
}

impl Drop for Trace {
	fn drop(&mut self) { self.Print(); }
}

/// Time one stage when tracing is enabled; otherwise run it directly.
fn Timed<T>(Trace:&mut Trace, Name:&'static str, Run:impl FnOnce() -> T) -> T {
	if !Trace.Enabled {
		return Run();
	}

	let Started = Trace.Clock.Uptime();

	let Answer = Run();

	Trace.Record(Name, Trace.Clock.Uptime().saturating_sub(Started));

	Answer
}

use std::{
	fmt::Write as _,
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use Compositional::Build::Build::Struct as Build;
use Hosted::Time::Clock as _;

use crate::{
	Config::{Cfg::Fn as EmitCfgFlags, Environment::Fn as PrewarmEnvironment},
	Fact::{
		Agent::EmitAgentDirectories::Fn as EmitAgentDirectories,
		Commands::EmitCommands::Fn as EmitCommands,
		Constants::EmitConstants::Fn as EmitConstants,
		EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims,
		Lifecycle::EmitLifecycle::Fn as EmitLifecycle,
		MainThreadOwnership::EmitMainThreadOwnership::Fn as EmitMainThreadOwnership,
		TauriConfig::EmitTauriConfig::Fn as EmitTauriConfig,
	},
	Model::{
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
			EmitTrackModel::Fn as EmitTrackModel,
		},
		Verify::{
			VerifyChannelMirror::Fn as VerifyChannelMirror,
			VerifyClaims::Fn as VerifyClaims,
			VerifyProtocolAuthority::Fn as VerifyProtocolAuthority,
		},
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Registry::{
		SettleExpandedRegistries::Fn as SettleExpandedRegistries,
		SettleRegistries::Fn as SettleRegistries,
	},
	Tauri,
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest,
	},
};
