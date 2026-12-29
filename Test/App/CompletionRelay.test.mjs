/**
 * # Element/Mountain/Test/App/CompletionRelay.test.mjs: static relay-shape
 * checks for `language:provideCompletions` across Mountain, Cocoon and Sky.
 *
 * Static checks (no build, no Mountain launch) for the completion relay:
 * - Mountain resolves every matching completion provider and keeps walking
 *   until a provider returns items (a narrow provider registered first must
 *   not mask the language's main completion provider).
 * - Mountain's compressed suggest DTO (`b` completions) is treated as empty
 *   only when `b` has no entries.
 * - Cocoon maps Mountain's positional arguments to the vanilla extHost
 *   `$provideCompletionItems(handle, resource, position, context, token)`
 *   signature, including the trigger context and cancellation stub.
 * - Sky inflates the real upstream compressed suggest result DTO (`a` default
 *   ranges, `b` completions, `c` isIncomplete, `x` cache id).
 *
 * Run: `node --test Element/Mountain/Test/App/CompletionRelay.test.mjs`.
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

const MountainProvider =
	"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider";

const Lookup = `${MountainProvider}/ProviderLookup/Lookup`;

const CompletionRaw = `${MountainProvider}/FeatureMethods/Dispatch/Resolve/CompletionItemsRaw.rs`;

test("Mountain exposes an all-matching provider lookup for completion", () => {
	const LookupRouter = Read(`${Lookup}.rs`);

	assert.match(LookupRouter, /pub mod GetMatchingProviders;/);

	const Matcher = Read(`${Lookup}/GetMatchingProviders.rs`);

	assert.match(Matcher, /pub\(crate\) async fn Fn\(/);

	assert.match(Matcher, /Provider\.ProviderType != feature_type/);

	assert.match(
		Matcher,
		/Provider\.MatchesSelector\(document_uri\.as_str\(\), &LanguageID\)/,
	);

	assert.match(Matcher, /Matching\.push\(Provider\.clone\(\)\)/);

	assert.match(Matcher, /ReconcileLifecycle\(Environment\)/);
});

test("Mountain completion relay walks matching providers until one returns items", () => {
	const Source = Read(CompletionRaw);

	assert.match(Source, /GetMatchingProviders::Fn\(/);

	assert.match(Source, /ProviderType::Enum::Completion/);

	assert.match(Source, /for registration in Matching/);

	assert.match(Source, /InvokeProvider::Dispatch::Fn::Fn\(/);

	assert.match(Source, /if Reply\.is_null\(\) \{\s*continue;/);

	assert.match(Source, /if IsCompletionReplyEmpty\(&Reply\)/);

	assert.match(Source, /FirstEmpty = Some\(\(Handle, Reply\)\)/);

	assert.match(Source, /RecordAndAnnotate::Fn\(/);

	// Compressed extHost suggest DTO: `b` is the completions array.
	assert.match(Source, /Object\.get\("b"\)/);

	assert.match(Source, /Object\.get\("suggestions"\)/);

	assert.match(Source, /Object\.get\("items"\)/);
});

test("both Mountain completion entry points share CompletionItemsRaw", () => {
	const Route = Read(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs",
	);

	assert.match(Route, /"language:provideCompletions" =>/);

	assert.match(Route, /Resolve::CompletionItemsRaw::Fn\(/);

	// The trigger context is forwarded raw (0 Invoke / 1 TriggerCharacter /
	// 2 Incomplete) rather than through the 1/2-only typed DTO.
	assert.match(Route, /Payload\s*\.get\("context"\)\s*\.cloned\(\)/);

	const Support = Read(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/LanguageFeatures/CreateSupportEffect.rs",
	);

	const Start = Support.indexOf('"provideCompletionItems" =>');

	assert.ok(Start >= 0, "MainThread provideCompletionItems arm exists");

	const Arm = Support.slice(Start, Start + 1800);

	assert.match(Arm, /Resolve::CompletionItemsRaw::Fn\(/);

	assert.match(Arm, /triggerKind/);
});

test("Cocoon maps completion position, trigger context and cancellation stub", () => {
	const Routes = Read(
		"Element/Cocoon/Source/Protocol/Reverse/Language/Route/LanguageFeatureRoutes.ts",
	);

	const Start = Routes.indexOf("$provideCompletionItems: {");

	assert.ok(Start >= 0, "$provideCompletionItems route exists");

	const End = Routes.indexOf("$provideDeclaration: {", Start);

	const Block = Routes.slice(Start, End);

	assert.match(Block, /LanguagePair\(Args, Method\)/);

	assert.match(Block, /LanguagePositionOf\(Args\[2\]\)/);

	assert.match(Block, /LanguageContextOf\(Args\[3\]\)/);

	assert.match(Block, /CancellationTokenStub/);

	assert.match(Block, /Proxy: "\$provideCompletionItems"/);
});

test("Sky inflates the upstream compressed suggest result DTO", () => {
	const Sky = Read(
		"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts",
	);

	const Start = Sky.indexOf("const NormalizeCompletions = (");

	assert.ok(Start >= 0, "NormalizeCompletions exists");

	const End = Sky.indexOf("const Uint32ArrayFrom = (", Start);

	const Block = Sky.slice(Start, End);

	assert.match(Block, /Response\.b/);

	assert.match(Block, /Response\.a/);

	assert.match(Block, /Response\.c === true/);

	assert.match(Block, /Response\.x/);

	assert.match(Block, /InflateCompletionItem\(/);

	// The completion provider forwards Monaco's trigger kind and character.
	const ProviderStart = Sky.indexOf('"completionProvider",');

	assert.ok(ProviderStart >= 0);

	const ProviderBlock = Sky.slice(ProviderStart, ProviderStart + 3200);

	assert.match(ProviderBlock, /triggerKind: Context\?\.triggerKind \?\? 0/);

	assert.match(
		ProviderBlock,
		/triggerCharacter: Context\?\.triggerCharacter/,
	);
});

// The extended runtime probe that used to live outside the repository is
// retired. Compressed completion results are covered by the in-repo Sky owner
// test `Element/Sky/Test/LanguageFeatures.test.ts` ("inflates the real upstream
// compressed suggest result DTO"). Keep an explicit, reasoned skip so the
// retired probe dependency is never silently treated as passing.
test(
	"extended language-features probe reads compressed completion results",
	{
		skip: "retired external probe; compressed completion result coverage lives in Element/Sky/Test/LanguageFeatures.test.ts",
	},
	() => {},
);
