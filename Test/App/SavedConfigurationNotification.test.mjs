/**
 * # Element/Mountain/Test/App/SavedConfigurationNotification.test.mjs: JSONC changed-key mirror behavior for saved user settings.
 *
 * ## Contract
 *
 * - `ChangedKeys` mirrors Mountain's saved-configuration key selection: JSONC
 *   comments/trailing commas are stripped, nested objects flatten to dotted
 *   leaf values, changed or removed keys are reported sorted and unique, and
 *   unchanged objects report no keys.
 *
 * ## Limits
 *
 * - Mirror behavior only; the former static Mountain source-artifact checks
 *   were retired as meta coverage. Mountain's Rust owner owns the write/rename
 *   capture and notify chain.
 *
 * Run: `node --test Element/Mountain/Test/App/SavedConfigurationNotification.test.mjs`.
 */
import assert from "node:assert/strict";
import { test } from "node:test";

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
