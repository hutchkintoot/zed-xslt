; A ▶ in the gutter next to the stylesheet's root element runs or debugs it.
(
  (element
    (STag
      (Name) @run
      (#match? @run "^[A-Za-z_][A-Za-z0-9_.-]*:(stylesheet|transform|package)$")))
  (#set! tag xslt-run)
)
