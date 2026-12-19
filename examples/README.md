# Sample project

A small XSLT project to try the extension with: open this folder in Zed.

- `xsl/v1-books.xsl`: XSLT 1.0, grouping with `xsl:key`. Its scenario writes `out/books.html`.
- `xsl/v2-group.xsl`: XSLT 2.0, `xsl:for-each-group` and a stylesheet function from `xsl/common.xsl`, which it includes.
- `xsl/v3-main.xsl`: XSLT 3.0, an initial template, maps and `xsl:iterate`. It needs no source document.
- `data/books.xml`: the data. `data/catalog.xml` names its stylesheet with `<?xml-stylesheet?>`.
- `errors/`: an XPath syntax error, an undeclared variable, and XSLT 2.0 in a `version="1.0"` stylesheet.
- `.zed/xslt.json`: a transformation scenario for each stylesheet.
- `.zed/debug.json`: debug configurations.

See [the manual](../docs/manual.md).
