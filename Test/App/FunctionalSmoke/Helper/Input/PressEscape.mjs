/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/PressEscape.mjs: Dispatches Escape through the CDP keyboard helper and ignores errors.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/PressEscape
 */

import keyChord from "./KeyChord.mjs";

export default async () => {
	try {
		await keyChord("Escape", "Escape", 27, 0);
	} catch {
		/* ignore */
	}
};
