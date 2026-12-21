// Drives Rest's compiled vanilla `IPCClient`/`ChannelClient` over stdio against
// the Rust `ChannelServer` (Test/ChannelServer.rs). Frame lines are hex:
// `SEND <hex>` from the client, `RECV <hex>` from the Rust server.
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";

const [IpcPath, BufferPath] = process.argv.slice(2);

const { IPCClient } = await import(pathToFileURL(IpcPath).href);

const { VSBuffer } = await import(pathToFileURL(BufferPath).href);

const listeners = new Set();

const protocol = {
	send(message) {
		const bytes = message?.buffer ?? message;

		process.stdout.write(
			"SEND " +
				Buffer.from(
					bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes),
				).toString("hex") +
				"\n",
		);
	},
	onMessage(listener) {
		listeners.add(listener);

		return {
			dispose() {
				listeners.delete(listener);
			},
		};
	},
};

createInterface({ input: process.stdin }).on("line", (line) => {
	if (!line.startsWith("RECV ")) return;

	const hex = line.slice(5).trim();

	if (!hex) return;

	const message = VSBuffer.wrap(Uint8Array.from(Buffer.from(hex, "hex")));

	for (const listener of listeners) listener(message);
});

const client = new IPCClient(protocol, "renderer");

const channel = client.getChannel("test");

console.log(
	"RESULT " + JSON.stringify(await channel.call("echo", ["hello", 42])),
);

try {
	await channel.call("missing", []);

	console.log("ERROR none");
} catch (error) {
	console.log("ERROR " + String(error.message));
}

try {
	await client.getChannel("nope").call("x", []);

	console.log("UNKNOWN none");
} catch (error) {
	console.log("UNKNOWN " + String(error.message));
}

const events = [];

const subscription = client.getChannel("storage").listen("onDidChangeStorage")(
	(data) => {
		events.push(data);

		console.log("EVENT " + JSON.stringify(data));
	},
);

await new Promise((resolve) => setTimeout(resolve, 600));

subscription.dispose();

console.log("DONE " + JSON.stringify(events));

process.exit(0);
