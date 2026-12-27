// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/UI.ts: DebugREPL workbench command bridge.
 *
 * @module Binary/Host/DebugREPL/Forms/UI
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Host/DebugREPL/Forms/UI.js`; `UI.rs` replaces the single
 *   payload expression placeholder with the JSON object
 *   `{ __LAND_COMMAND__, __LAND_ARGS__ }`. No runtime parser or token binder
 *   is involved.
 * - Resolves the live workbench command service and awaits
 *   `executeCommand(__LAND_BIND__.__LAND_COMMAND__, ...__LAND_BIND__.__LAND_ARGS__)`:
 *   the workbench
 *   service first, then the services facade.
 * - The command result is JSON-stringified separately from the envelope, so a
 *   circular / BigInt / function result becomes
 *   `result:null, serialized:false, note:"..."` while the command itself still
 *   counts as succeeded.
 *
 * ## Limits
 *
 * - The command runs in the renderer with its normal UI side effects.
 */

(async (__LAND_BIND__) => {
	var W = globalThis.__CEL_WORKBENCH__;

	var S = globalThis.__CEL_SERVICES__;

	var H = null;

	var via = null;

	if (W && W.commands && typeof W.commands.executeCommand === "function") {
		H = W.commands;

		via = "workbench";
	} else if (
		S &&
		S.Commands &&
		typeof S.Commands.executeCommand === "function"
	) {
		H = S.Commands;

		via = "services";
	}

	if (!H) {
		return {
			ok: false,
			reason: "no workbench command service: neither __CEL_WORKBENCH__.commands.executeCommand nor __CEL_SERVICES__.Commands.executeCommand is present (workbench not booted yet, or this route has no workbench)",
			unavailable: true,
		};
	}

	var R = await H.executeCommand(
		__LAND_BIND__.__LAND_COMMAND__,
		...__LAND_BIND__.__LAND_ARGS__,
	);

	var payload = null;

	var serialized = true;

	var note = null;

	try {
		var s = JSON.stringify(R);

		if (s === undefined) {
			serialized = false;

			note = "result is " + typeof R + " (nothing to serialize)";
		} else {
			payload = JSON.parse(s);
		}
	} catch (e) {
		serialized = false;

		note = "non-serializable result: " + String((e && e.message) || e);
	}

	return {
		note: note,
		ok: true,
		result: payload,
		serialized: serialized,
		via: via,
	};
})(__LAND_BIND_PAYLOAD__);
