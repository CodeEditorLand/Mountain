// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebKitServer/Command.ts: execute one workbench command.
 *
 * @module Binary/Debug/WebKitServer/Command
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Host/Debug/WebKitServer/Command.js`; `WebKitServer.rs`
 *   includes that output for the `POST /command` route and replaces the
 *   single payload expression placeholder with the JSON
 *   object `{ __LAND_COMMAND_ARGS__, __LAND_COMMAND_ID__ }`. No runtime
 *   parser or token binder is involved.
 * - Resolves the workbench command service and runs
 *   `executeCommand(id, ...args)`, returning `{ ok, result }` or
 *   `{ ok: false, error }` as JSON.
 *
 * ## Limits
 *
 * - Returns `{"error":"command service unavailable"}` when no command service
 *   is reachable.
 */

(async (__LAND_BIND__) => {
	try {
		const cs =
			require("vs/platform/commands/common/commands").CommandsRegistry;

		const svcID =
			require("vs/platform/instantiation/common/instantiation").IInstantiationService;

		const ws = (globalThis.MonacoEnvironment || globalThis).__workbench__;

		// Resolve through the workbench command service if available.
		const cmdSvc =
			ws?.commandService ||
			ws?.services?.get?.(
				require("vs/platform/commands/common/commands").ICommandService,
			);

		if (!cmdSvc)

			return JSON.stringify({ error: "command service unavailable" });

		return JSON.stringify({
			ok: true,
			result:
				(await cmdSvc.executeCommand(
					__LAND_BIND__.__LAND_COMMAND_ID__,
					...__LAND_BIND__.__LAND_COMMAND_ARGS__,
				)) ?? null,
		});
	} catch (e) {
		return JSON.stringify({ error: String(e?.stack || e), ok: false });
	}
})(__LAND_BIND_PAYLOAD__);
