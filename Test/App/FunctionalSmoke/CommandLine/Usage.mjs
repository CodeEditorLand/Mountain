/**
 * # Mountain/Test/App/FunctionalSmoke/CommandLine/Usage.mjs: Prints the entry header usage text.
 *
 * @module Test/App/FunctionalSmoke/CommandLine/Usage
 */

import fs from "node:fs";
import { fileURLToPath } from "node:url";

export default () => {
	process.stdout.write(
		fs
			.readFileSync(
				fileURLToPath(
					new URL("../../FunctionalSmoke.mjs", import.meta.url),
				),
				"utf8",
			)
			.split("\n")
			.filter((l) => l.startsWith("//"))
			.map((l) => l.replace(/^\/\/ ?/, ""))
			.join("\n") + "\n",
	);
};
