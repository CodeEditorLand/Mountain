<table>
	<tr>
		<td colspan="1">
			<h3 align="center">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://editor.land/Dark/Image/GitHub/Land.svg" />
					<source media="(prefers-color-scheme: light)" srcset="https://editor.land/Image/GitHub/Land.svg" />
					<img width="28" alt="Land Logo" src="https://editor.land/Image/GitHub/Land.svg" />
				</picture>
			</h3>
		</td>
		<td colspan="3" valign="top">
			<h3 align="center">
				Mountain Binaries&#x2001;📦
			</h3>
		</td>
	</tr>
</table>

---

# **[`Mountain`][Mountain] ⛰️ Binaries**&#x2001;📦&#x2001;Staged Executables for Bundling

This directory, `Binary/`, is a temporary staging area for executables that
`Maintain Build` selects and prepares. It supports application "flavours" that
bundle specific sidecar runtimes.

## Purpose and Workflow

The Land Code Editor supports different runtimes for its extension host, such as
various versions of Node.js. Bundling every possible runtime into one
application would be inefficient and bloat the installer.

To solve this, the `Binary/` directory is used as part of a "just-in-time"
bundling process:

1.  **Selection:** During the build, `Maintain Build` reads the sidecar version
    from `--NodeVersion` (or the `NODE_VERSION` environment variable), for
    example `Node.js v22`.
2.  **Staging:** The build copies the selected executable from
    `Element/SideCar/<target-triple>/NODE/<version>/` into this `Binary/`
    directory. The source is `node.exe` on Windows and `bin/node` on Unix. The
    staged file is named `node-<target-triple>` (`node-<target-triple>.exe` on
    Windows).
3.  **Bundling:** The build updates `tauri.conf.json` so `bundle.externalBin`
    points at `Binary/node`. Tauri then bundles the staged
    `node-<target-triple>` file into the application installer.
4.  **Cleanup:** The build restores `tauri.conf.json` and `Cargo.toml` when it
    finishes. The staged binary under `Binary/` remains and is ignored by Git.

This ensures that the final application installer is lean and contains only the
one required sidecar runtime. The source tree stays clean because the staged
files are ignored by Git.

> [!IMPORTANT]
>
> This directory is managed automatically by the build system. Its contents are
> transient and **should not be committed to version control**. It should be
> included in your project's `.gitignore` file.

---

**Parent Project**:
[`Mountain`](https://github.com/CodeEditorLand/Mountain/tree/Current/README.md) ⛰️
| **Related Directory**:
[`SideCar`](https://github.com/CodeEditorLand/SideCar/tree/Current/README.md) 🚃

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
