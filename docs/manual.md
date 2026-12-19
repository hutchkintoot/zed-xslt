# XSLT (Saxon) for Zed: manual

This extension makes Zed an XSLT 1.0, 2.0 and 3.0 editor backed by Saxon-HE. Saxon checks your stylesheets as you type. You can complete, look up, navigate and rename across the include/import tree, run transformations in Zed's terminal, and step through them in Zed's debugger.

The screenshots come from the sample project in [`examples/`](../examples). Open that folder in Zed to follow along. Shortcuts are Zed's defaults on Linux. Every command can also be found in the command palette (**ctrl-shift-p**).

- [Setting up](#setting-up)
- [The sample project](#the-sample-project)
- [Editing](#editing)
- [Running transformations](#running-transformations)
- [Debugging](#debugging)
- [Troubleshooting](#troubleshooting)

## Setting up

You need:

- **Java 21 or newer.** The extension uses the `java` setting, then `JAVA_HOME`, then `java` on the `PATH`.
- **The `xslt` command**, for the run tasks only. It is a small launcher that runs the jar the extension downloaded:

  ```sh
  curl -fsSL -o ~/.local/bin/xslt https://github.com/hutchkintoot/xslt-tools/releases/latest/download/xslt
  chmod +x ~/.local/bin/xslt
  ```

The language server and the debugger don't need the launcher. The extension downloads [xslt-tools](https://github.com/hutchkintoot/xslt-tools), which bundles Saxon-HE, from its latest release the first time you open a stylesheet.

Install the extension as a dev extension: run **zed: install dev extension** and choose your clone of this repository. Zed compiles it with Rust, so Rust must be installed with rustup.

Files ending in `.xsl` and `.xslt` open as **XSLT**, as the status bar shows. To treat another buffer as XSLT, use **language selector: toggle** (**ctrl-k m**). For other file names, add a pattern to Zed's settings:

```json
"file_types": { "XSLT": ["*.xsl.xml"] }
```

## The sample project

```
examples/
├── .zed/xslt.json         transformation scenarios
├── .zed/debug.json        debug configurations
├── data/books.xml         four books
├── data/catalog.xml       an XML file with an <?xml-stylesheet?>
├── xsl/v1-books.xsl       XSLT 1.0: grouping with xsl:key, writes out/books.html
├── xsl/v2-group.xsl       XSLT 2.0: for-each-group, a stylesheet function, xsl:include
├── xsl/common.xsl         included by v2-group.xsl
├── xsl/v3-main.xsl        XSLT 3.0: an initial template, maps, xsl:iterate
└── errors/                three broken stylesheets
```

![v2-group.xsl open in Zed](images/editor.png)

The ▶ in the gutter, next to the root `xsl:stylesheet`, runs the stylesheet (see [Running transformations](#running-transformations)).

## Editing

### Errors as you type

A moment after you stop typing, Saxon compiles the stylesheet. Errors are underlined. The message shows on hover, in the status bar and in **diagnostics: deploy** (**ctrl-shift-m**). **F8** jumps to the next error.

![An undeclared variable, underlined, with Saxon's message](images/diagnostics.png)

What gets checked:

- Unsaved changes, including changes in stylesheets you include or import.
- A module that is only included or imported is compiled through the stylesheet that includes it. `common.xsl` uses `$currency`, which is declared in `v2-group.xsl`, and that is not an error.
- XPath in `select`, `test`, `match` and value templates, with Saxon's error code.

### Version warnings

Saxon runs a `version="1.0"` stylesheet in backwards-compatible mode, so it accepts XSLT 2.0 instructions and functions in it. A browser or libxslt would not. The extension warns about every instruction, attribute and function newer than the stylesheet's `version`:

![xsl:for-each-group flagged in a version 1.0 stylesheet](images/version.png)

### Completion

Completion opens as you type, or with **ctrl-space**.

- After `<xsl:`, you get the instructions allowed where you are, for the stylesheet's version. Required attributes are filled in.
- Attribute names, and values such as `method`, `mode` or `as` types.
- In XPath (`select`, `test`, `match`, `{…}`): functions for the stylesheet's version, axes, your stylesheet functions, and `$` variables in scope.
- Template names in `call-template`, parameter names in `with-param`, key names in `key('…')`, and files in `href`.

![Completing XSLT instructions after <xsl:](images/completion.png)

The grey line above the list, with **Alt**, is a suggestion from Zed's own edit prediction, not from this extension.

`$` offers the variables in scope, with their declaration and where it is:

![Completing variables in a select attribute](images/xpath-completion.png)

### Hover

Hover the mouse over a name, or press **ctrl-k ctrl-i**. For your own functions, templates and variables you see the declaration and the file. For instructions, attributes and built-in functions you see what they do and the version that introduced them.

![Hover over f:money, declared in common.xsl](images/hover.png)

![Hover over current-group()](images/hover-builtin.png)

### Go to definition, references and rename

They work across the whole include/import tree, for variables and parameters, functions, named templates, modes, keys and attribute sets.

- **Go to definition** (**F12**, or ctrl-click) jumps to the declaration, in another stylesheet if need be. On the `href` of `xsl:include` or `xsl:import`, or a literal `doc('…')`, it opens the file.
- **Find all references** (**alt-shift-F12**) lists every use.
- With the cursor on a name, its other uses in the file are highlighted.

![Go to definition opened f:money in common.xsl](images/definition.png)

![All references to $currency, in both stylesheets](images/references.png)

**Rename** (**F2**) renames it everywhere it is used. Variables are scoped correctly, so a local `$total` in one template is not confused with another one elsewhere.

![Renaming $currency](images/rename.png)

### Outline

**outline: toggle** (**ctrl-shift-o**) lists the stylesheet's includes and imports, templates, functions, variables and parameters, keys, modes and attribute sets. Variables and parameters inside a template are nested under it. Type to filter, then Enter to jump. The breadcrumb above the editor shows where the cursor is.

![The outline of v2-group.xsl](images/outline.png)

## Running transformations

### Running a stylesheet

Click the ▶ next to `xsl:stylesheet`, or run **task: spawn** (**alt-shift-t**). Both offer:

- **XSLT: run FILE**: `xslt run FILE`. It runs the first scenario that uses the file, as its stylesheet or as its source.
- **XSLT: pick a scenario for FILE**: lists the scenarios and asks for one in the terminal.

![The run tasks for v2-group.xsl](images/tasks.png)

The result appears in Zed's terminal panel. The first line says what ran: the stylesheet, the source document and the parameters.

![The result of v2-group.xsl](images/run.png)

`v2-group.xsl` declares `$currency` with a default of `$`, yet the totals are in euros. That's because the scenario "authors (2.0)" in `.zed/xslt.json` sets `currency` to `€`.

A task runs the file **as saved on disk**, so save before you run. **task: rerun** (**alt-t**) runs the last task again.

Without a scenario, a stylesheet starts at its `xsl:initial-template` (3.0) or at a template named `main`. An XML file with an `<?xml-stylesheet href="…"?>`, such as `data/catalog.xml`, runs with that stylesheet, but you need to run it from a terminal (`xslt run data/catalog.xml`): the tasks are only offered in XSLT files.

### Output files

When a scenario has an `output`, the result is written there and the file opens in Zed:

![v1-books.xsl wrote out/books.html, which opened in Zed](images/output.png)

Whether it opens in the same window follows Zed's `cli_default_open_behavior` setting.

### Picking a scenario

**XSLT: pick a scenario** lists every scenario in the project, those that use the current file first. Type a number and Enter:

![The scenario list in the terminal](images/pick.png)

### Scenarios

Scenarios, like Oxygen's transformation scenarios, live in `.zed/xslt.json` at the project root. `.xslt/scenarios.json` works too, and other editors read it as well. The file allows `//` comments.

```jsonc
{
  "scenarios": [
    {
      "name": "books by genre (1.0)",
      "stylesheet": "xsl/v1-books.xsl",
      "source": "data/books.xml",
      "output": "out/books.html",          // omit to print the result in the terminal
      "params": { "title": "My library" }  // "?name": an XPath expression instead of a string
    },
    {
      "name": "decades (3.0)",
      "stylesheet": "xsl/v3-main.xsl",
      "initialTemplate": "xsl:initial-template"   // instead of a source document; "initialMode" also works
    }
  ]
}
```

Paths are relative to the folder that holds `.zed/`. The full format is described in [xslt-tools' README](https://github.com/hutchkintoot/xslt-tools#running-transformations).

### Errors

Errors and `xsl:message` output are printed as `file:line:column: …`. Ctrl-click the location in the terminal to jump there.

![A compile error in the terminal](images/run-error.png)

## Debugging

The debugger works like Oxygen's XSLT debugger, within what Zed's debug panel can show.

### Starting a session

Run **debugger: start** (**F4**). It lists the configurations in `.zed/debug.json`:

```json
[
  { "label": "XSLT: debug current file", "adapter": "XSLT", "request": "launch", "file": "$ZED_FILE" },
  { "label": "XSLT: debug 'authors (2.0)'", "adapter": "XSLT", "request": "launch", "scenario": "authors (2.0)" }
]
```

![The debug configurations of the sample project](images/debug-start.png)

- **`file`** runs a file the way `xslt run` would, so with its scenario. `$ZED_FILE` is the current file.
- **`scenario`** runs a named scenario.
- **`stylesheet`**, **`source`**, **`output`**, **`params`**, **`initialTemplate`** and **`initialMode`** spell the run out instead.
- **`stopOnEntry`** stops at the first instruction.

The ▶ in the gutter also offers to debug the run tasks. All arguments are listed in [xslt-tools' README](https://github.com/hutchkintoot/xslt-tools#debugger).

### Breakpoints and stepping

**F9** sets a breakpoint on the current line. Right-click a breakpoint to give it a condition, in XPath (`$total > 20`), or a hit count. **shift-F9** makes a log point, which prints a message instead of stopping: `total is {$total}`.

The buttons at the top left of the debug panel continue, step over, step into and step out. *Step over* stays at the current template level, so it does not descend into `xsl:apply-templates`.

### The stack and variables

When it stops, the **Frames** list shows the templates, named templates and functions being run. Below the top frame, a `context:` entry shows the context node, with its line in the XML.

**Variables** has three scopes:

- **Context:** the context item `.`, `position()`, `last()`, the mode, `current-group()` and `current-grouping-key()`, `regex-group()`, and where the context node is in the source.
- **Locals** and **Globals.**

Nodes, sequences, maps and arrays expand.

![Stopped in v2-group.xsl, with the Context scope open](images/debug-variables.png)

### Evaluating XPath

Type XPath in the debug console's **Evaluate** field. It is evaluated in the selected frame, with its context item and variables. Hovering a variable in the stylesheet shows its value, and watch expressions work the same way.

![Evaluating XPath in the debug console](images/debug-console.png)

The result of the transformation streams into the console too, unless the run has an `output` file. So does `xsl:message` output.

### Breakpoints in the XML source

Set a breakpoint on a line of the source document. The debugger stops when a node on that line becomes the context item, wherever that happens in the stylesheet. Here a breakpoint on `<book id="b3">` stopped in the template that matches `book`:

![A breakpoint in books.xml stopped in template match="book"](images/debug-source-breakpoint.png)

### What isn't available

Mapping output back to the instruction that wrote it, trace history, profiling, and calling your own `xsl:function`s from the debug console.

## Troubleshooting

**The run tasks don't appear in a new buffer.** Zed offers no tasks in a buffer that has never been saved, even one set to XSLT. Save the stylesheet to a file first.

**The ▶ is there, but the task fails with "xslt: command not found".** Install the `xslt` command (see [Setting up](#setting-up)). Zed takes the `PATH` from your shell, so `~/.local/bin` must be on the `PATH` your shell sets up.

**`xslt` says it can't find a jar.** The launcher uses the jar the extension downloaded, which happens the first time Zed opens an XSLT file. Open one, then run the task again. The other ways it finds a jar are in [xslt-tools' README](https://github.com/hutchkintoot/xslt-tools#install).

**No errors, completion or hover.** The language server may not have started. **zed: open log** shows why, for example Java not found or the download failing. The server's own messages are in **dev: open language server logs**, under *XSLT Language Server*. Offline on first use, set the `jar` setting to a local xslt-tools jar.

**The language server or the debugger needs other options.** Settings go under `lsp.xslt-ls` in Zed's `settings.json`: the Java to use, a local jar, and JVM options. They are listed in the [README](../README.md#settings).

**Working on the extension itself.** After you change it, run **zed: rebuild dev extension**. Changes to `languages/xslt/tasks.json` take effect only after Zed is restarted. After changing the jar, run **editor: restart language server**.
