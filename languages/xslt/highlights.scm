;; XML declaration

"xml" @keyword

[ "version" "encoding" "standalone" ] @property

(EncName) @string.special

(VersionNum) @number

[ "yes" "no" ] @boolean

;; Processing instructions

(PI) @embedded

(PI (PITarget) @keyword)

;; Element declaration

(elementdecl
  "ELEMENT" @keyword
  (Name) @tag)

(contentspec
  (_ (Name) @property))

"#PCDATA" @type.builtin

[ "EMPTY" "ANY" ] @string.special.symbol

[ "*" "?" "+" ] @operator

;; Entity declaration

(GEDecl
  "ENTITY" @keyword
  (Name) @constant)

(GEDecl (EntityValue) @string)

(NDataDecl
  "NDATA" @keyword
  (Name) @label)

;; Parsed entity declaration

(PEDecl
  "ENTITY" @keyword
  "%" @operator
  (Name) @constant)

(PEDecl (EntityValue) @string)

;; Notation declaration

(NotationDecl
  "NOTATION" @keyword
  (Name) @constant)

(NotationDecl
  (ExternalID
    (SystemLiteral (URI) @string.special)))

;; Attlist declaration

(AttlistDecl
  "ATTLIST" @keyword
  (Name) @tag)

(AttDef (Name) @property)

(AttDef (Enumeration (Nmtoken) @string))

(DefaultDecl (AttValue) @string)

[
  (StringType)
  (TokenizedType)
] @type.builtin

(NotationType "NOTATION" @type.builtin)

[
  "#REQUIRED"
  "#IMPLIED"
  "#FIXED"
] @attribute

;; Entities

(EntityRef) @constant

((EntityRef) @constant.builtin
 (#any-of? @constant.builtin
   "&amp;" "&lt;" "&gt;" "&quot;" "&apos;"))

(CharRef) @constant

(PEReference) @constant

;; External references

[ "PUBLIC" "SYSTEM" ] @keyword

(PubidLiteral) @string.special

(SystemLiteral (URI) @markup.link)

;; Processing instructions

(XmlModelPI "xml-model" @keyword)

(StyleSheetPI "xml-stylesheet" @keyword)

(PseudoAtt (Name) @property)

(PseudoAtt (PseudoAttValue) @string)

;; Doctype declaration

(doctypedecl "DOCTYPE" @keyword)

(doctypedecl (Name) @type)

;; Tags: XSLT instructions stand out from literal result elements

((STag (Name) @keyword)
 (#match? @keyword "^xsl:"))
((STag (Name) @tag)
 (#not-match? @tag "^xsl:"))

((ETag (Name) @keyword)
 (#match? @keyword "^xsl:"))
((ETag (Name) @tag)
 (#not-match? @tag "^xsl:"))

((EmptyElemTag (Name) @keyword)
 (#match? @keyword "^xsl:"))
((EmptyElemTag (Name) @tag)
 (#not-match? @tag "^xsl:"))

;; Attributes: XPath expressions and patterns are highlighted apart from plain values

(Attribute (Name) @property)

((Attribute
   (Name) @_name
   (AttValue) @string.special)
 (#any-of? @_name "select" "test" "match" "group-by" "group-adjacent" "group-starting-with" "group-ending-with" "use" "use-when" "value" "from" "count" "initial-value" "key" "for-each-item" "for-each-source" "xpath" "context-item" "with-params" "xsl:use-when"))

((Attribute
   (Name) @_name
   (AttValue) @string)
 (#not-any-of? @_name "select" "test" "match" "group-by" "group-adjacent" "group-starting-with" "group-ending-with" "use" "use-when" "value" "from" "count" "initial-value" "key" "for-each-item" "for-each-source" "xpath" "context-item" "with-params" "xsl:use-when"))

;; Delimiters & punctuation

[
 "<?" "?>"
 "<!" "]]>"
 "<" ">"
 "</" "/>"
] @punctuation.delimiter

[ "(" ")" "[" "]" ] @punctuation.bracket

[ "\"" "'" ] @punctuation.delimiter

[ "," "|" "=" ] @operator

;; Text

(CharData) @markup

(CDSect
  (CDStart) @markup.heading
  (CData) @markup.raw
  "]]>" @markup.heading)

;; Misc

(Comment) @comment

(ERROR) @error
