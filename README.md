# XSLT for Zed

Edit, validate, run and debug XSLT 1.0, 2.0 and 3.0 stylesheets in [Zed](https://zed.dev), with Saxon-HE.

This extension adds the XSLT language to Zed, with highlighting, an outline, run tasks and debugger integration. The work itself is done by [xslt-tools](https://github.com/hutchkintoot/xslt-tools), an editor-neutral language server, debug adapter and runner. The extension downloads it from xslt-tools' latest release.

The [manual](docs/manual.md) walks through every feature with screenshots, using the sample project in [`examples/`](examples).

## Requirements

- **Java 21 or newer.** The extension looks at the `java` setting, then `JAVA_HOME`, then `java` on the `PATH`.
- **For the run tasks**, the small `xslt` launcher on the `PATH` (see [Running transformations](#running-transformations)). The language server and the debugger don't need it.

## Install

In Zed, open the Extensions page (**zed: extensions** in the command palette), search for **XSLT (Saxon)** and install it. To work on the extension itself, see [Development](#development).

`.xsl` and `.xslt` files open as **XSLT**. To use other file names, such as `.xml` stylesheets, add this to Zed's settings:

```json
"file_types": { "XSLT": ["*.xsl.xml"] }
```

## Settings

All optional, in Zed's `settings.json`:

```json
"lsp": {
  "xslt-ls": {
    "settings": {
      "java": "/usr/lib/jvm/java-21-openjdk/bin/java",
      "jar": "~/.local/share/xslt-tools/xslt-tools.jar",
      "jvm_args": ["-Xss8m", "-Xmx1g"]
    },
    "initialization_options": { "validateDelayMs": 400, "loadExtensions": false }
  }
}
```

- **`jar`** uses a local xslt-tools jar instead of downloading one. Use it for development, or when offline on first use.
- **`jvm_args`** replaces the default JVM options, `-Xss8m -XX:+UseSerialGC`.
- **`validateDelayMs`** is how long the language server waits after a change before validating.
- **`loadExtensions`** lets the language server run the project's Saxon initializer, so calls to its Java extension functions are checked. It is off by default because that runs the project's own code as soon as you open one of its stylesheets: turn it on only for projects you trust.

The language server and the debugger both use these settings.

## Editing

You get diagnostics from Saxon as you type, warnings for features newer than the stylesheet's `version`, completion, hover docs, go to definition, references and rename across the include/import tree, and an outline. Your own functions are completed by namespace URI, with their signature, and hover and completion show the comment or `xd:doc` written before them. Includes and imports are followed through the project's XML catalogs. The details are in [xslt-tools' README](https://github.com/hutchkintoot/xslt-tools#language-server).

## Running transformations

Transformation scenarios, like Oxygen's, live in `.zed/xslt.json` (or the editor-neutral `.xslt/scenarios.json`). The format is described in [xslt-tools' README](https://github.com/hutchkintoot/xslt-tools#running-transformations); `examples/` has a working set. The same file can list the project's XML catalogs (`catalogs`, or else `XML_CATALOG_FILES` is used) and a Saxon initializer for Java extension functions (`classpath` and `initializer`); running, debugging and the language server all use them.

The ▶ next to the stylesheet's root element (or **task: spawn**) offers:

- **XSLT: run FILE**: runs `xslt run FILE`. When the run writes an output file, it opens in Zed.
- **XSLT: pick a scenario**: lists the scenarios and asks for one in the terminal.

Errors and `xsl:message` output appear as `file:line:col: …`, which Zed's terminal links to the source.

These tasks run the `xslt` command, a small launcher that uses the jar the extension downloaded, so it follows the extension's updates. Install it once:

```sh
curl -fsSL -o ~/.local/bin/xslt https://github.com/hutchkintoot/xslt-tools/releases/latest/download/xslt
chmod +x ~/.local/bin/xslt
```

`~/.local/bin` must be on the `PATH`. The launcher works as long as the extension has downloaded the jar, which happens the first time Zed opens an XSLT file. See [xslt-tools](https://github.com/hutchkintoot/xslt-tools#install) for the other ways it finds a jar.

## Debugging

The debugger works like Oxygen's XSLT debugger, within what Zed's debugger panel can show. Start it from the debug panel with a configuration in `.zed/debug.json`:

```json
[
  { "label": "XSLT: debug current file", "adapter": "XSLT", "request": "launch", "file": "$ZED_FILE" },
  { "label": "XSLT: debug books", "adapter": "XSLT", "request": "launch", "scenario": "books" },
  { "label": "XSLT: debug explicitly", "adapter": "XSLT", "request": "launch",
    "stylesheet": "xsl/books.xsl", "source": "data/books.xml", "params": { "lang": "en" }, "stopOnEntry": true }
]
```

`catalogs`, `classpath` and `initializer` in a configuration replace the project's for that session.

The ▶ in the gutter also offers to debug the run tasks.

| Oxygen | Here |
|---|---|
| Breakpoints in the stylesheet | Line breakpoints, with XPath conditions (`$i > 3`), hit counts and log points (`total is {$total}`) |
| Breakpoints in the XML source | Set a breakpoint on a line of the source document: the debugger stops when a node on that line becomes the context item |
| Step into / over / out | The same; *over* stays at the current template level, so it does not descend into `xsl:apply-templates` |
| Stack | Templates (`template match="book"`), named templates, functions, global variables being evaluated |
| Source highlight of the context node | The frame below the top one, `context: <book id="b2">`, points at the context node in the XML: select it to open the source there. Nodes of trees the stylesheet built itself have no place in a file, so they get no such frame |
| Variables | **Context** (`.`, `position()`, `last()`, mode, template rule, `current-group()`, `current-grouping-key()`, `regex-group()`), **Locals** (constant ones included), **Globals**; nodes, sequences, maps and arrays expand |
| XPath watch / evaluation | Watch expressions, the debug console, breakpoint conditions and log points evaluate XPath in the selected frame, with its context item and variables, and XSLT's own functions (`current-group()`, `key()`, `document()`, …) as they stand there. Hovering a variable shows its value |
| Output view | The result streams into the debug console (or goes to `output`); `xsl:message` output too |

Not available: mapping output back to the instruction that wrote it, trace history, profiling, and calls to your own `xsl:function`s from the debug console.

## Development

To try a change, install the extension from a clone as a dev extension. You need Rust installed with rustup, which Zed uses to compile dev extensions, and Zed must be restarted after installing Rust so it finds `cargo`.

1. Uninstall XSLT (Saxon) from the Extensions page if it is installed from the registry.
2. Clone this repository.
3. In Zed, run **zed: install dev extension** from the command palette and choose the clone.

```sh
cargo fmt --check
cargo clippy --release --target wasm32-wasip2 -- -D warnings
cargo build --release --target wasm32-wasip2    # check that the extension compiles
```

CI (`.github/workflows/ci.yml`) runs the same three on pushes to `main` and on pull requests, and checks that the JSON files parse.

To work on the server at the same time, build xslt-tools and point the `jar` setting at it. After changing the extension, use **Rebuild** on it in Zed's Extensions page. After changing the jar, run **editor: restart language server**.

The extension declares the `xml` grammar at the same revision as Zed's XML extension and the XSpec extension. When the XML extension moves to a new revision, update `extension.toml` here too.

`debug_adapter_schemas/XSLT.json` is a copy of xslt-tools' `schemas/debug-launch.schema.json`. Update it when the launch arguments change.

## License

MIT, see [LICENSE](LICENSE).
