<?xml version="1.0" encoding="UTF-8"?>
<!-- A module included by v2-group.xsl: it uses $currency, which is declared there. -->
<xsl:stylesheet version="2.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
                xmlns:xs="http://www.w3.org/2001/XMLSchema"
                xmlns:f="urn:example:functions"
                exclude-result-prefixes="xs f">

  <!-- Formats an amount in $currency with two decimals: 1234.5 gives $1,234.50. -->
  <xsl:function name="f:money" as="xs:string">
    <xsl:param name="amount" as="xs:decimal"/>
    <xsl:sequence select="concat($currency, format-number($amount, '#,##0.00'))"/>
  </xsl:function>

  <xsl:template name="footer">
    <xsl:param name="count" as="xs:integer"/>
    <p class="footer"><xsl:value-of select="$count"/> books</p>
  </xsl:template>
</xsl:stylesheet>
