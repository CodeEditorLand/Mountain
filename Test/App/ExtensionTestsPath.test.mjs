/**
 * # Element/Mountain/Test/App/ExtensionTestsPath.test.mjs: static contract checks
 * for the upstream extension-host test wiring.
 *
 * Static checks (no build, no app launch) for the one chain that runs a staged
 * upstream extension-host suite in the stock workbench:
 * - Mountain CLI `--extensionDevelopmentPath` / `--ExtensionTestsPath` parse into
 *   `CLI::LaunchOverrides`.
 * - `ConstructExtensionHostInitializationData` sends `extensionDevelopmentLocationURI`
 *   and `extensionTestsLocationURI` to Cocoon; `ConstructSandboxConfiguration`
 *   reports `extensionDevelopmentPath` (string[]) and `extensionTestsPath`
 *   (string) so Wind emits the native window-configuration args.
 * - Wind `ResolveConfiguration` forwards both args to the stock
 *   `NativeWorkbenchEnvironmentService`, which triggers `_handleExtensionTests`.
 * - Cocoon routes `$extensionTestsExecute` and `nativeHost:exit` propagates the
 *   test runner exit code through `Binary::Shutdown::Exit`.
 * - Rest emits each suite's derived launch contract and Maintain Scenario runs
 *   it through the `extension-suite` action with forwardable packaged argv.
 *
 * Run: `node --test Element/Mountain/Test/App/ExtensionTestsPath.test.mjs`.
 */
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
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

const ReadTree = (Relative) => {
	const Files = [];
	const Collect = (Directory) => {
		for (const Entry of readdirSync(Directory, { withFileTypes: true })) {
			const Full = join(Directory, Entry.name);
			if (Entry.isDirectory()) {
				Collect(Full);
			} else if (Entry.name.endsWith(".rs")) {
				Files.push(Full);
			}
		}
	};
	Collect(join(RepoRoot, Relative));
	Files.sort();
	return Files.map((File) => readFileSync(File, "utf8")).join("\n");
};

const CliVerb = "Element/Mountain/Configuration/Source/CLI/Verb.rs";
const InitData =
	"Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs";
const Sandbox =
	"Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs";
const Resolve =
	"Element/Wind/Source/Function/Install/Function/ResolveConfiguration.ts";
const ExitFunnel =
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/Exit.rs";
const TestRunnerRoutes =
	"Element/Cocoon/Source/Protocol/Reverse/Testing/Route/TestRunnerRequestRoutes.ts";
const RestExtension =
	"Element/Rest/Configuration/Source/Test/Build/Extension.rs";
const RestExtensionLeaves =
	"Element/Rest/Configuration/Source/Test/Build/Extension";
const ScenarioRunner = "Element/Maintain/Scenario/Source/Runner.rs";
const ScenarioPackaged = "Element/Maintain/Scenario/Source/Adapter/Packaged.rs";
const ScenarioSchema = "Element/Maintain/Scenario/Source/Schema.rs";
const ScenarioDefinition =
	"Element/Maintain/Scenario/Source/Definition/ConformanceExtensionSuites.toml";

test("Mountain CLI parses the VS Code extension dev/test launch flags", () => {
	const Text = Read(CliVerb);
	assert.match(Text, /#\[arg\(long = "extensionDevelopmentPath"\)\]/u);
	assert.match(
		Text,
		/#\[arg\(long = "ExtensionTestsPath", alias = "extensionTestsPath"\)\]/u,
	);
	assert.match(Text, /ExtensionDevelopmentPath:Vec<PathBuf>/u);
	assert.match(Text, /ExtensionTestsPath:Option<PathBuf>/u);
});

test("Cocoon init data carries both extension dev/test locations", () => {
	const Text = Read(InitData);
	assert.match(Text, /LaunchOverridesRef\s*\.\s*ExtensionDevelopmentPath/u);
	assert.match(Text, /LaunchOverridesRef\s*\.\s*ExtensionTestsPath/u);
	assert.match(
		Text,
		/"extensionDevelopmentLocationURI": ExtensionDevelopmentLocations/u,
	);
	assert.match(Text, /"extensionTestsLocationURI": ExtensionTestsLocation/u);
});

test("Sandbox configuration reports upstream NativeParsedArgs spelling", () => {
	const Text = Read(Sandbox);
	assert.match(
		Text,
		/"extensionDevelopmentPath": match LaunchOverrides\.ExtensionDevelopmentPath\.is_empty\(\)/u,
	);
	assert.match(
		Text,
		/"extensionDevelopmentKind": match LaunchOverrides\.ExtensionDevelopmentKind\.is_empty\(\)/u,
	);
	assert.match(
		Text,
		/"extensionTestsPath": LaunchOverrides\s*\.\s*ExtensionTestsPath\s*\.\s*as_ref\(\)\s*\.\s*map\(\|Path\| Path\s*\.\s*to_string_lossy\(\)\s*\.\s*into_owned\(\)\)/u,
	);
});

test("Wind forwards both window-configuration args to the native workbench", () => {
	const Text = Read(Resolve);
	assert.match(Text, /extensionDevelopmentPath\?: string\[\];/u);
	assert.match(Text, /extensionTestsPath\?: string;/u);
	assert.match(Text, /Array\.isArray\(Raw\["extensionDevelopmentPath"\]\)/u);
	assert.match(Text, /typeof Raw\["extensionTestsPath"\] === "string"/u);
	assert.match(
		Text,
		/\{ extensionDevelopmentPath: ExtensionDevelopmentPathList \}/u,
	);
	assert.match(Text, /\{ extensionTestsPath: ExtensionTestsPathValue \}/u);
});

test("extension test runner route and native exit code funnel exist", () => {
	assert.match(
		Read(TestRunnerRoutes),
		/CreateGeneratedRoutes\("Request", \["\$extensionTestsExecute"\]\)/u,
	);
	const Exit = Read(ExitFunnel);
	assert.match(Exit, /crate::Binary::Shutdown::Exit::Fn\(/u);
	assert.match(Exit, /"IPCNativeHostExit"/u);
	assert.match(
		Exit,
		/Arguments\)\.get\(0\)\.and_then\(::serde_json::Value::as_i64\)/u,
	);
});

test("Rest emits each suite launch contract from one helper owner", () => {
	const Text = [Read(RestExtension), ReadTree(RestExtensionLeaves)].join("\n");
	assert.match(
		Text,
		/pub fn Fn\(Suite: &Suite\) -> Vec<String>/u,
	);
	assert.match(
		Text,
		/pub fn Fn\(Suite: &Suite\) -> Vec<Vec<String>>/u,
	);
	assert.match(
		Text,
		/pub fn Fn\(Suite: &Suite\) -> &'static str/u,
	);
	assert.match(Text, /pub fn Fn\(Suite: &Suite\) -> &'static \[&'static str\]/u);
	assert.match(Text, /"arguments": Compose_Launch_Arguments\(Each\)/u);
	assert.match(Text, /"payload": Compose_Web_Payload_Pairs\(Each\)/u);
	assert.match(Text, /"workspaceKind": Resolve_Workspace_Kind\(Each\)/u);
	assert.match(Text, /"--extensionDevelopmentPath"/u);
	assert.match(Text, /"--ExtensionTestsPath"/u);
	assert.match(Text, /"--EnableProposedAPI"/u);
	assert.match(Text, /"--Workspace"/u);
	assert.match(Text, /"--Folder"/u);
});

test("Maintain Scenario forwards packaged argv and runs manifest suites", () => {
	const Packaged = Read(ScenarioPackaged);
	assert.match(Packaged, /pub Arguments:Vec<String>/u);
	assert.match(Packaged, /&Request\.Arguments,/u);
	const Schema = Read(ScenarioSchema);
	assert.match(Schema, /Action::ExtensionSuite => \{/u);
	assert.match(
		Schema,
		/Action::PackagedLaunch => \{\s*&\[\s*"name",\s*"package_directory",\s*"workspace",\s*"arguments",/u,
	);
	const Runner = Read(ScenarioRunner);
	assert.match(Runner, /Action::ExtensionSuite => \{/u);
	assert.match(Runner, /pub fn Extension_Suite_Rows\(/u);
	assert.match(Runner, /pub fn Extension_Suite_Arguments\(/u);
	assert.match(Runner, /"--user-data-dir"/u);
	assert.match(Runner, /Total > 0 && Failed == 0/u);
	const Definition = Read(ScenarioDefinition);
	assert.match(Definition, /Action = "extension-suite"/u);
	assert.match(Definition, /package_directory=/u);
	assert.match(Definition, /manifest=/u);
	assert.match(Definition, /"path":"passedAll"/u);
});
