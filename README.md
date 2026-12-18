# XSLT for Zed (Saxon-HE)

Edit, validate, run and debug XSLT 1.0, 2.0 and 3.0 stylesheets in Zed.
The server is editor-neutral (standard LSP and DAP), so other editors can use it too: see [Other editors](#other-editors).

| Part | What it is |
|---|---|
| `extension/` | The Zed extension (Rust → WebAssembly): the XSLT language, highlighting, outline, run tasks, and the glue that starts the server and the debugger. |
| `server/` | `xslt-tools.jar` (Java 21+, Saxon-HE 12.9 bundled): `xslt run`, the language server (`lsp`) and the debug adapter (`dap`). |
| `examples/` | Stylesheets for each version, an include/import tree, broken stylesheets, and scenarios. The tests use them. |

## Install

Needs Java 21 or newer, Maven, and Rust installed with rustup (Zed compiles dev extensions with it).

```sh
make install            # jar → ~/.local/share/xslt-tools/, `xslt` command → ~/.local/bin/
```

Then in Zed: command palette → **zed: install dev extension** → choose the `extension/` folder.
Zed must be able to find `cargo`: restart Zed after installing Rust so it picks up `~/.cargo/bin`.

`.xsl` and `.xslt` files open as **XSLT**. To use another extension (`.xml` stylesheets), add to Zed settings:

```json
"file_types": { "XSLT": ["*.xsl.xml"] }
```

## Language server

- **Diagnostics** from Saxon as you type (unsaved buffers included). A module that is only `xsl:include`d or `xsl:import`ed is compiled through the stylesheet that includes it, so its references to the including stylesheet's variables are not errors.
- **Version warnings**: an instruction, attribute or function newer than the stylesheet's `version` (say `xsl:for-each-group` or `upper-case()` in a `version="1.0"` stylesheet) is flagged. Saxon itself runs such a stylesheet in backwards-compatible mode, but an XSLT 1.0 processor (a browser, libxslt) would not.
- **Completion**: `xsl:` elements allowed where you are, for the stylesheet's version, with required attributes filled in; attribute names and values (`method`, `mode`, `as` types…); in XPath (`select`, `test`, `match`, `{…}` value templates, text value templates): functions for the version, `$` variables in scope, stylesheet functions, axes; template names in `call-template`, parameter names in `with-param`, key names in `key('…')`, files in `href`.
- **Hover** docs for instructions, attributes and functions; for your own variables, functions and templates, their declaration.
- **Go to definition / references / highlight / rename** for variables and parameters (scoped correctly, including `for`/`let` range variables), functions, named templates, modes, keys and attribute sets, across the whole include/import tree. `href`s in `xsl:include`/`xsl:import` and literal `doc('…')` URIs open the file.
- **Outline** of templates, functions, global variables and parameters, keys, modes.

Settings (Zed `settings.json`), all optional:

```json
"lsp": {
  "xslt-ls": {
    "settings": {
      "java": "/usr/lib/jvm/java-21-openjdk/bin/java",
      "jar": "~/.local/share/xslt-tools/xslt-tools.jar",
      "jvm_args": ["-Xss8m", "-Xmx1g"]
    },
    "initialization_options": { "validateDelayMs": 400 }
  }
}
```

## Running transformations

Scenarios, like Oxygen's transformation scenarios, live in `.zed/xslt.json` or `.xslt/scenarios.json` in the project (JSON with `//` comments allowed). The editor-neutral `.xslt/scenarios.json` wins if a folder has both. Paths are relative to the folder holding `.zed/` or `.xslt/`:

```jsonc
{
  "scenarios": [
    {
      "name": "books",
      "stylesheet": "xsl/books.xsl",
      "source": "data/books.xml",
      "output": "out/books.html",          // omit to print the result in the terminal
      "params": { "lang": "en", "?limit": "10 * 2" },   // "?name": an XPath expression
      "initialTemplate": "xsl:initial-template",           // instead of a source document
      "initialMode": "toc"
    }
  ]
}
```

The ▶ next to the stylesheet's root element (or **task: spawn**) offers:

- **XSLT: run FILE** — `xslt run FILE`; when the run writes an output file, it opens in Zed
- **XSLT: pick a scenario** — lists the scenarios and asks for one in the terminal

`xslt run FILE` picks what to do like this:

1. The first scenario that uses FILE as its stylesheet or source.
2. A stylesheet without a scenario starts at its `xsl:initial-template` (3.0) or a template named `main`.
3. An XML document without a scenario uses its `<?xml-stylesheet href="…"?>`.

Errors and `xsl:message` output appear as `file:line:col: …`, which Zed's terminal links to the source.
From the shell: `xslt run FILE [--scenario NAME | --pick] [--no-open]`, `xslt scenarios`.

The output file opens in the editor whose terminal the run happens in: Zed (`zed`, then `zeditor`), VS Code (`code`), Neovim (`nvim --remote` to the parent Neovim) or Emacs (`emacsclient`). In a plain terminal nothing opens. `XSLT_EDITOR` overrides this with a command of your own; the file is appended to it, and `xslt` waits for it to exit, so a terminal editor such as `XSLT_EDITOR=hx` works too. `--no-open` skips opening.

Saxon-HE runs all three versions: `version="1.0"` stylesheets in backwards-compatible mode, 2.0 and 3.0 natively (with XPath 3.1). Schema-aware processing (`xsl:import-schema`), streaming and other Saxon-PE/EE features are not available.

## Debugging

The debugger works like Oxygen's XSLT debugger, within what Zed's debugger panel can show.

Start it from the debug panel with a configuration in `.zed/debug.json`:

```json
[
  { "label": "XSLT: debug current file", "adapter": "XSLT", "request": "launch", "file": "$ZED_FILE" },
  { "label": "XSLT: debug books", "adapter": "XSLT", "request": "launch", "scenario": "books" },
  { "label": "XSLT: debug explicitly", "adapter": "XSLT", "request": "launch",
    "stylesheet": "xsl/books.xsl", "source": "data/books.xml", "params": { "lang": "en" }, "stopOnEntry": true }
]
```

The ▶ in the gutter also offers to debug the run tasks.

| Oxygen | Here |
|---|---|
| Breakpoints in the stylesheet | Line breakpoints, with XPath conditions (`$i > 3`), hit counts and log points (`total is {$total}`) |
| Breakpoints in the XML source | Set a breakpoint on a line of the source document: the debugger stops when a node on that line becomes the context item |
| Step into / over / out | The same; *over* stays at the current template level, so it does not descend into `xsl:apply-templates` |
| Stack | Templates (`template match="book"`), named templates, functions, global variables being evaluated |
| Source highlight of the context node | The frame below the top one, `context: <book id="b2">`, points at the context node in the XML: select it to open the source there |
| Variables | **Context** (`.`, `position()`, `last()`, mode, template rule, `current-group()`, `current-grouping-key()`, `regex-group()`), **Locals**, **Globals**; nodes, sequences, maps and arrays expand |
| XPath watch / evaluation | Watch expressions and the debug console evaluate XPath in the selected frame, with its context item and variables. Hovering a variable shows its value |
| Output view | The result streams into the debug console (or goes to `output`); `xsl:message` output too |

Not available: mapping output back to the instruction that wrote it, trace history, profiling, and calls to your own `xsl:function`s from the debug console.

## Other editors

`xslt lsp` and `xslt dap` speak plain LSP and DAP over stdio, so any editor with an LSP or DAP client can use them. Run `make install` first so the `xslt` command is on the `PATH` (or use `java -Xss8m -jar ~/.local/share/xslt-tools/xslt-tools.jar` in its place). Without the Zed extension you get the language server, the debugger and `xslt run`, but not the XSLT highlighting and outline, which come from the extension.

- Initialization option `validateDelayMs` (default 400) sets how long the server waits after a change before validating.
- Completion uses snippets (tab stops for attribute values and arguments) when the client says it supports them, and plain text otherwise.

**Neovim** (0.11+), in `init.lua`. Neovim already gives `.xsl`/`.xslt` the filetype `xslt`:

```lua
vim.lsp.config("xslt_ls", { cmd = { "xslt", "lsp" }, filetypes = { "xslt" }, root_markers = { ".xslt", ".zed", ".git" } })
vim.lsp.enable("xslt_ls")

-- debugger, with nvim-dap
local dap = require("dap")
dap.adapters.xslt = { type = "executable", command = "xslt", args = { "dap" } }
dap.configurations.xslt = {
  { type = "xslt", request = "launch", name = "Run this file", file = "${file}", cwd = "${workspaceFolder}" },
}
```

**Helix**, in `languages.toml`:

```toml
[language-server.xslt-ls]
command = "xslt"
args = ["lsp"]

[[language]]
name = "xslt"
scope = "text.xml.xslt"
file-types = ["xsl", "xslt"]
grammar = "xml"
block-comment-tokens = { start = "<!--", end = "-->" }
language-servers = ["xslt-ls"]
```

**Emacs** (eglot), assuming `.xsl` files open in `nxml-mode`:

```elisp
(add-to-list 'eglot-server-programs '(nxml-mode . ("xslt" "lsp")))
```

**VS Code** can't start a language server from settings alone: it needs a small extension that launches `xslt lsp` with `vscode-languageclient`, and declares a debugger type that runs `xslt dap`.

The debugger's launch settings are the same everywhere: `file`, `scenario`, `stylesheet`, `source`, `output`, `params`, `initialTemplate`, `initialMode`, `stopOnEntry`, `cwd` (see `extension/debug_adapter_schemas/XSLT.json`).

## Development

```sh
make test          # Java tests: language features, and full debug sessions over DAP
make extension     # check the extension compiles
```

After changing the server, run `make install` again and restart the language server in Zed (**editor: restart language server**).
