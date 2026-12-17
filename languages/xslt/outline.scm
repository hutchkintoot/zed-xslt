; Templates, functions, global variables and parameters, keys, modes, attribute sets, includes.
(element
  (STag
    (Name) @context
    (Attribute
      (Name) @_attr
      (AttValue) @name))
  (#match? @context "^xsl:(template|function|variable|param|key|mode|attribute-set|accumulator|character-map)$")
  (#any-of? @_attr "name" "match")) @item

(element
  (EmptyElemTag
    (Name) @context
    (Attribute
      (Name) @_attr
      (AttValue) @name))
  (#match? @context "^xsl:(template|function|variable|param|key|mode|attribute-set|include|import|use-package)$")
  (#any-of? @_attr "name" "match" "href")) @item
