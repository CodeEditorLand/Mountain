// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebkitServer/Commands.ts: list registered workbench commands.
 *
 * @module Binary/Debug/WebkitServer/Commands
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Debug/WebkitServer/Commands.js`; `WebkitServer.rs` includes
 *   that output for the `GET /commands` route's `EvalJS` call.
 * - Reads `CommandsRegistry.getCommands()` through the workbench `require` and
 *   returns up to 5000 command ids as a JSON array.
 *
 * ## Limits
 *
 * - Returns `{"error": String(e)}` when the workbench command registry is not
 *   reachable.
 */

(async function(){
	try {

		const r = require(vs/platform/commands/common/commands);

		const all = r.CommandsRegistry.getCommands();

		return JSON.stringify(Array.from(all.keys()).slice(0, 5000));
	} catch (e) { return JSON.stringify({error:String(e)}); }
})()
