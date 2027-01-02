/**
 * Static contract check for `.code-workspace` boot entry and multi-root
 * propagation. No Rust/Cargo build is required: it inspects the authored
 * sources and exercises the renderer-side query/identifier normalization with
 * Node's built-in APIs.
 *
 * Classification (task-160): authored static contract check kept intentionally;
 * the inspected CLI/workspace/Mountain/Wind boot wiring has no equivalent
 * behavior test anchored in Mountain/Test yet.
 *
 * Run: node Element/Mountain/Test/multiroot-workspace-static-check.mjs
 */

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const Mountain = join(dirname(fileURLToPath(import.meta.url)), "..");
const Land = join(Mountain, "..", "..");

const Read = (RelativePath) => readFileSync(join(Land, RelativePath), "utf8");

const Sources = {
	CLIOutcome: Read(
		"Element/Mountain/Configuration/Source/Binary/Initialize/CLIParse/Outcome.rs",
	),
	CLIParse: Read(
		"Element/Mountain/Configuration/Source/Binary/Initialize/CLIParse.rs",
	),
	CLITest: Read(
		"Element/Mountain/Configuration/Source/Binary/Initialize/CLIParse/Test.rs",
	),
	FolderQuery: Read(
		"Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/FolderQuery.rs",
	),
	IsWorkspaceFile: Read(
		"Element/Mountain/Configuration/Source/Binary/Initialize/CLIParse/IsWorkspaceFile.rs",
	),
	ParseRun: Read(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",
	),
	ParseWorkspaceFile: Read(
		"Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/ParseWorkspaceFile.rs",
	),
	Prepare: Read(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/State/Prepare.rs",
	),
	WindConfiguration: Read(
		"Element/Wind/Source/Function/Install/Function/ResolveConfiguration.ts",
	),
	WorkspaceName: Read(
		"Element/Mountain/Configuration/Source/Environment/Workspace/WorkspaceProvider/Contract/ImplWorkspaceProvider/Folders/GetWorkSpaceName.rs",
	),
};

const Checks = [
	[
		"CLIParse reads a `.code-workspace` file into workspace mode",
		() => {
			assert.match(Sources.CLIParse, /IsWorkspaceFile::Fn/);
			assert.match(Sources.CLIParse, /LoadWorkspace/);
			assert.match(Sources.CLIParse, /ParseWorkspaceFile::Fn/);
			assert.match(
				Sources.CLIParse,
				/WorkspaceFile:Some\(WorkspaceFile\)/,
			);
			assert.match(
				Sources.CLIParse,
				/WorkspaceFolders:Document\.Folders/,
			);
		},
	],
	[
		"the workspace predicate requires an existing `.code-workspace` file",
		() => {
			assert.match(Sources.IsWorkspaceFile, /Path\.is_file\(\)/);
			assert.match(Sources.IsWorkspaceFile, /code-workspace/);
			assert.match(Sources.IsWorkspaceFile, /eq_ignore_ascii_case/);
		},
	],
	[
		"the shared parser resolves folders through ToWorkspaceFolders",
		() => {
			assert.match(Sources.ParseWorkspaceFile, /ToWorkspaceFolders::Fn/);
			assert.match(Sources.ParseWorkspaceFile, /Url::from_file_path/);
			assert.match(Sources.ParseWorkspaceFile, /file_stem\(\)/);
			assert.match(Sources.ParseWorkspaceFile, /get\("folders"\)/);
		},
	],
	[
		"the CLI boot path propagates `--Workspace` and positional workspace files",
		() => {
			assert.match(Sources.ParseRun, /WorkSpaceConfigurationPath/);
			assert.match(Sources.ParseRun, /PositionalWorkspace/);
			assert.match(Sources.ParseRun, /IsWorkspaceFile::Fn/);
			assert.match(Sources.ParseRun, /Targets\.retain/);
		},
	],
	[
		"Prepare seeds configuration path and parsed folders",
		() => {
			assert.match(
				Sources.Prepare,
				/SetConfigurationPath\(Some\(WorkspaceFile\.clone\(\)\)\)/,
			);
			assert.match(Sources.Prepare, /Launch\.WorkspaceFolders\.iter\(\)/);
			assert.match(Sources.Prepare, /SetWorkSpaceFolders\(Folders\)/);
			assert.match(Sources.Prepare, /\.WorkspaceName/);
			assert.match(
				Sources.Prepare,
				/SetInitialWorkspace\(\s*Launch\.WorkspaceFile\.clone\(\),\s*Launch\.Folders\.first\(\)\.cloned\(\),\s*\)/,
			);
		},
	],
	[
		"the initial window query emits a `workspace=` file URI",
		() => {
			assert.match(Sources.FolderQuery, /append_pair\("workspace"/);
			assert.match(Sources.FolderQuery, /Url::from_file_path/);
			assert.match(Sources.FolderQuery, /append_pair\("folder"/);
			assert.match(
				Sources.FolderQuery,
				/Initial\.WorkspaceFile\.as_deref\(\)/,
			);
		},
	],
	[
		"extension-host workspace name derives from the workspace file stem",
		() => {
			assert.match(Sources.WorkspaceName, /GetConfigurationPath\(\)/);
			assert.match(Sources.WorkspaceName, /file_stem\(\)/);
			assert.match(Sources.WorkspaceName, /GetDisplayName\(\)/);
		},
	],
	[
		"Wind reads `?workspace=` and emits a multi-root `configPath` identifier",
		() => {
			assert.match(
				Sources.WindConfiguration,
				/SearchParams\.get\("workspace"\)/,
			);
			assert.match(Sources.WindConfiguration, /configPath: WorkspaceURI/);
			assert.match(
				Sources.WindConfiguration,
				/MultiRootWorkspace \?\? FolderWorkspace/,
			);
			assert.match(
				Sources.WindConfiguration,
				/isInitialStartup: !FolderParam && !WorkspaceParam/,
			);
		},
	],
	[
		"authored CLIParse tests cover workspace, single-folder and promotion modes",
		() => {
			assert.match(
				Sources.CLITest,
				/fn Resolves_Workspace_File_Folders_And_Name\(\)/,
			);
			assert.match(
				Sources.CLITest,
				/fn Keeps_Single_Folder_Mode_For_Explicit_Directory\(\)/,
			);
			assert.match(
				Sources.CLITest,
				/fn Promotes_Workspace_File_Passed_As_Folder\(\)/,
			);
			assert.match(Sources.CLIOutcome, /pub WorkspaceFile:Option/);
			assert.match(Sources.CLIOutcome, /pub WorkspaceFolders:Vec/);
		},
	],
	[
		"the `workspace=` file URI query round-trips into Wind's URI path",
		() => {
			const FileURI = "file:///D:/work/smoketest.code-workspace";

			const Value = new URLSearchParams(
				`?workspace=${encodeURIComponent(FileURI)}`,
			).get("workspace");

			assert.equal(Value, FileURI);

			assert.equal(
				decodeURIComponent(new URL(Value).pathname),
				"/D:/work/smoketest.code-workspace",
			);
		},
	],
];

let Passed = 0;

for (const [Name, Check] of Checks) {
	try {
		Check();
		Passed += 1;
		console.log(`PASS ${Name}`);
	} catch (Error) {
		console.error(`FAIL ${Name}: ${Error.message}`);
		process.exitCode = 1;
	}
}

console.log(`${Passed}/${Checks.length} static checks passed`);
