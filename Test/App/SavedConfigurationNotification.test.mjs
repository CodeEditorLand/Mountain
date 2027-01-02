/**
 * # Element/Mountain/Test/App/SavedConfigurationNotification.test.mjs: static
 * and mirror-behavior checks for saved user-settings propagation and the
 * document-symbol outline retry.
 *
 * Static checks (no build, no Mountain launch) for:
 * - Mountain capturing the previous user `settings.json` before a file write
 *   or rename and notifying Sky + Cocoon after a successful save.
 * - Mountain deriving changed dotted keys from JSONC before/after text,
 *   clearing the parse cache, re-merging and sending `configuration.changed`.
 * - Sky retrying an empty `language:provideDocumentSymbols` reply on a bounded
 *   backoff so quick outline does not cache an empty outline.
 *
 * Run: `node --test Element/Mountain/Test/App/SavedConfigurationNotification.test.mjs`.
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const RepoRoot = join(
	dirname(fileURLToPath(import.meta.url)),
	"..",
	"..",
	"..",
	"..",
);

const Read = (Relative) => readFileSync(join(RepoRoot, Relative), "utf8");

const UpdateValue =
	"Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/UpdateValue";

/** Mirror of ConfigurationProvider::Runtime::ChangedKeys: JSONC text -> dotted leaf values. */
const KeysOf = (Text) => {
	const Parsed = JSON.parse(
		Text.replace(/\/\*[\s\S]*?\*\//g, "")
			.replace(/(^|[^:])\/\/.*$/gm, "$1")
			.replace(/,\s*([}\]])/g, "$1"),
	);
	const Out = new Map();

	const Flatten = (Value, Prefix) => {
		if (
			Value !== null &&
			typeof Value === "object" &&
			!Array.isArray(Value)
		) {
			const Entries = Object.entries(Value);

			if (Entries.length === 0 && Prefix.length > 0) {
				Out.set(Prefix, "{}");

				return;
			}

			for (const [Key, Each] of Entries) {
				Flatten(Each, Prefix.length === 0 ? Key : `${Prefix}.${Key}`);
			}

			return;
		}

		if (Prefix.length > 0) Out.set(Prefix, JSON.stringify(Value));
	};

	if (
		Parsed !== null &&
		typeof Parsed === "object" &&
		!Array.isArray(Parsed)
	) {
		Flatten(Parsed, "");
	}

	return Out;
};

/** Mirror of the Rust changed-key selection. */
const ChangedKeys = (PreviousText, CurrentText) => {
	const Old = KeysOf(PreviousText);
	const New = KeysOf(CurrentText);
	const Keys = [];

	for (const [Key, Value] of New) {
		if (Old.get(Key) !== Value) Keys.push(Key);
	}

	for (const Key of Old.keys()) {
		if (!New.has(Key)) Keys.push(Key);
	}

	return [...new Set(Keys)].sort();
};

test("saved settings derive changed keys from JSONC before and after text", () => {
	assert.deepEqual(
		ChangedKeys(
			"{\n\t// keep comments and trailing commas\n}\n",
			'{\n\t"css.lint.emptyRules": "error",\n}\n',
		),
		["css.lint.emptyRules"],
	);

	assert.deepEqual(
		ChangedKeys(
			'{\n\t"css.lint.emptyRules": "warning",\n\t"editor.wordWrap": "on",\n}\n',
			'{\n\t"css.lint.emptyRules": "error",\n\t"editor.wordWrap": "on",\n}\n',
		),
		["css.lint.emptyRules"],
	);

	assert.deepEqual(
		ChangedKeys('{ "css.lint.emptyRules": "warning" }', "{}"),
		["css.lint.emptyRules"],
	);

	assert.deepEqual(
		ChangedKeys(
			'{ "editor.wordWrap": "on" }',
			'{ "editor.wordWrap": "on" }',
		),
		[],
	);
});

test("Mountain captures and reloads saved user settings", () => {
	const RouterSource = Read(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke/DispatchRows.rs",
	);

	assert.match(
		RouterSource,
		/CaptureSavedConfiguration::Fn as CaptureSavedConfiguration/,
	);
	assert.match(
		RouterSource,
		/NotifySavedConfiguration::Fn as NotifySavedConfiguration/,
	);

	const WriteArm = RouterSource.match(
		/File::Write::Const \| Store::Foundation::Vocabulary::IPC::File::Write_File::Const => \{[\s\S]*?Outcome\s*\},/,
	);

	assert.ok(WriteArm, "writeFile arm must wrap the native write");

	assert.match(
		WriteArm[0],
		/CaptureSavedConfiguration\(&RunTime\.Environment, &Target\)\.await/,
	);
	assert.match(WriteArm[0], /FileWriteNative\(Arguments\)\.await/);
	assert.match(WriteArm[0], /if Outcome\.is_ok\(\)/);
	assert.match(
		WriteArm[0],
		/NotifySavedConfiguration\(&RunTime\.Environment, &PreviousText, &Target\)\.await/,
	);

	for (const Arm of [
		/File::Move::Const \| Store::Foundation::Vocabulary::IPC::File::Rename::Const => \{[\s\S]*?Outcome\s*\},/,
		/"file:renameFileAtomic" => \{[\s\S]*?Outcome\s*\},/,
	]) {
		const Matched = RouterSource.match(Arm);

		assert.ok(Matched, "rename arm must wrap the native rename");

		assert.match(
			Matched[0],
			/CaptureSavedConfiguration\(&RunTime\.Environment, &Target\)\.await/,
		);
		assert.match(Matched[0], /Arguments\.get\(1\)/);
		assert.match(Matched[0], /if Outcome\.is_ok\(\)/);
		assert.match(
			Matched[0],
			/NotifySavedConfiguration\(&RunTime\.Environment, &PreviousText, &Target\)\.await/,
		);
	}

	const Module = Read(`${UpdateValue}.rs`);

	assert.match(Module, /pub mod CaptureSavedConfiguration;/);
	assert.match(Module, /pub mod NotifySavedConfiguration;/);

	const Capture = Read(`${UpdateValue}/CaptureSavedConfiguration.rs`);

	assert.match(Capture, /PathExtraction::Fn::Fn/);
	assert.match(Capture, /UserdataDir::ResolveConfiguration::Fn/);
	assert.match(Capture, /\.join\("settings\.json"\)/);
	assert.match(
		Capture,
		/tokio::fs::read_to_string\(&TargetPath\)\.await\.unwrap_or_default\(\)/,
	);

	const Notify = Read(`${UpdateValue}/NotifySavedConfiguration.rs`);

	assert.match(Notify, /StripJSONC::Fn/);
	assert.match(Notify, /ChangedKeys::Fn/);
	assert.match(Notify, /Change::Change::FromKeys/);
	assert.match(Notify, /ReloadAndPublish/);

	const CaptureClassification = Read(
		`${UpdateValue}/CaptureSavedConfiguration.rs`,
	);

	assert.match(CaptureClassification, /WireAffectsSavedConfiguration/);
	assert.match(CaptureClassification, /"file:writeFile" => 0usize/);
	assert.match(CaptureClassification, /"file:renameFileAtomic" => 1usize/);

	const FastPath = RouterSource.match(
		/#\[cfg\(feature = "ReactorCommands"\)\][\s\S]*?ReactorCommands::Dispatch::TryWithContext/,
	);

	assert.ok(FastPath, "ReactorCommands fast path must remain present");
	assert.match(FastPath[0], /SavedConfigurationWire/);

	const Publish = Read(`${UpdateValue}/PublishConfigurationChange.rs`);

	assert.match(Publish, /ClearSettingsFileCache::Fn\(\s*\)/);
	assert.match(
		Publish,
		/Loading::Load::Fn::Fn\(\s*Environment,?\s*\)\s*\.await/,
	);
	assert.match(
		Publish,
		/EmitSkyConfigurationChanged::Fn\(Environment, First\)/,
	);
	assert.match(
		Publish,
		/SendCocoonConfigurationChanged::Fn\(\s*Environment,\s*Change,?\s*\)\s*\.await/,
	);
});

test("Sky document symbol provider retries transient empty replies on a bounded backoff", () => {
	const Implementations = Read(
		"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Value/ProviderImplementations.ts",
	);

	const Start = Implementations.indexOf('["documentSymbolProvider"');

	assert.ok(Start >= 0, "documentSymbolProvider entry must exist");

	const End = Implementations.indexOf('"codeActionProvider"', Start);

	assert.match(
		Implementations.slice(Start, End),
		/\["documentSymbolProvider", DocumentSymbolProvider\(Runtime\)\]/,
		"documentSymbolProvider entry sits before codeActionProvider",
	);

	const Provider = Read(
		"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Provider/DocumentSymbolProvider.ts",
	);

	assert.match(
		Provider,
		/const Extended\s*=\s*Language\.length > 0 && Language !== "plaintext";/,
	);
	assert.match(Provider, /const RetryDelays = Extended/);
	assert.match(
		Provider,
		/\[0, 400, 600, 800, 1000, 1200, 1500, 1800, 2000, 2500\]/,
	);
	assert.match(Provider, /\[0, 200, 400, 600, 800, 1050\]/);
	assert.match(Provider, /for \(const Delay of RetryDelays\)/);
	assert.match(
		Provider,
		/if \(Token\?\.isCancellationRequested\) return \[\];/,
	);
	assert.match(Provider, /language:provideDocumentSymbols/);
	assert.match(Provider, /Symbols = ArrayOf\([\s\S]*?"symbols",\s*\);/);
	assert.match(Provider, /if \(Symbols\.length > 0\) return Symbols;/);
});

test("user settings resolution targets the User profile directory", () => {
	const Resolve = Read(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/ResolveConfiguration.rs",
	);

	assert.match(
		Resolve,
		/Ok\(Root\.join\(Common::Profile::Layout::Storage::UserDir::Const\)\)/,
	);
	assert.match(Resolve, /Value\.trim\(\)\.is_empty\(\)/);
	assert.match(Resolve, /app_config_dir\(\)/);

	assert.match(
		Read(`${UpdateValue}/CaptureSavedConfiguration.rs`),
		/ResolveConfiguration::Fn\([\s\S]*?\.join\("settings\.json"\)/,
	);
});

test("extension activation relays are not starved by fire-and-forget command activation", () => {
	const Commands = Read(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",
	);

	const Start = Commands.indexOf('"fireCommandActivationEvent" =>');

	assert.ok(Start >= 0, "fireCommandActivationEvent effect must exist");

	const Effect = Commands.slice(Start, Start + 2200);

	assert.match(Effect, /tokio::spawn\(async move \{/);
	assert.match(Effect, /\$activateByEvent/);
	assert.match(Effect, /Ok\(json!\(null\)\)/);
	assert.ok(
		Effect.indexOf("tokio::spawn") < Effect.indexOf("$activateByEvent"),
		"the Cocoon activation round-trip must be spawned before replying",
	);

	const Relay = Read(
		"Element/Cocoon/Source/Protocol/Relay/Function/Transport/CreateRelay.ts",
	);

	assert.match(
		Relay,
		/const ActivationTimeout = Options\.Timeout \?\? 30_000;/,
	);
	for (const Method of [
		"initializeExtensionStorage",
		"setValue",
		"registerExtensionStorageKeysToSync",
		"fireCommandActivationEvent",
	]) {
		assert.match(Relay, new RegExp(`"${Method}"`));
	}

	assert.match(Relay, /ActivationMethods\.has\(WireMethod\)/);
});
