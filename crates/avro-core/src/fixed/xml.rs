//! Just enough XML to read `.avrolayout` files: elements, text, CDATA,
//! comments and processing instructions. Attributes are skipped, DTDs are
//! ignored. Good enough for the files the Avro Keyboard layout editor writes.

/// An element and its content.
#[derive(Debug, Default)]
pub(super) struct Element {
    pub name: String,
    pub children: Vec<Element>,
    text: String,
    cdata: Option<String>,
}

impl Element {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            ..Default::default()
        }
    }

    /// First child element called `name`.
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }

    /// The element's value as the Delphi DOM (MSXML) reports it: the first
    /// CDATA section verbatim, otherwise the (entity decoded) text without
    /// the surrounding whitespace.
    pub fn value(&self) -> String {
        match &self.cdata {
            Some(c) => c.clone(),
            None => decode_entities(self.text.trim()),
        }
    }
}

/// Parse `src` and return the root element.
pub(super) fn parse(src: &str) -> Result<Element, String> {
    // XML end-of-line handling: CR LF and lone CR read as LF.
    let normalized;
    let src = if src.contains('\r') {
        normalized = src.replace("\r\n", "\n").replace('\r', "\n");
        normalized.as_str()
    } else {
        src
    };
    let mut rest = src.strip_prefix('\u{feff}').unwrap_or(src);
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;

    fn attach(
        stack: &mut [Element],
        root: &mut Option<Element>,
        el: Element,
    ) -> Result<(), String> {
        if let Some(parent) = stack.last_mut() {
            parent.children.push(el);
        } else if root.is_none() {
            *root = Some(el);
        } else {
            return Err("more than one root element".into());
        }
        Ok(())
    }

    fn skip_past<'a>(s: &'a str, end: &str) -> Result<&'a str, String> {
        s.find(end)
            .map(|i| &s[i + end.len()..])
            .ok_or_else(|| format!("missing `{end}`"))
    }

    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("<?") {
            rest = skip_past(r, "?>")?;
        } else if let Some(r) = rest.strip_prefix("<!--") {
            rest = skip_past(r, "-->")?;
        } else if let Some(r) = rest.strip_prefix("<![CDATA[") {
            let end = r.find("]]>").ok_or("unterminated CDATA section")?;
            let top = stack.last_mut().ok_or("CDATA outside the root element")?;
            if top.cdata.is_none() {
                top.cdata = Some(r[..end].to_string());
            }
            rest = &r[end + 3..];
        } else if let Some(r) = rest.strip_prefix("<!") {
            rest = skip_past(r, ">")?;
        } else if let Some(r) = rest.strip_prefix("</") {
            let end = r.find('>').ok_or("unterminated closing tag")?;
            let name = r[..end].trim();
            let el = stack
                .pop()
                .ok_or_else(|| format!("unexpected `</{name}>`"))?;
            if el.name != name {
                return Err(format!("`<{}>` closed by `</{name}>`", el.name));
            }
            attach(&mut stack, &mut root, el)?;
            rest = &r[end + 1..];
        } else if let Some(r) = rest.strip_prefix('<') {
            let end = tag_end(r).ok_or("unterminated tag")?;
            let (inner, self_closing) = match r[..end].strip_suffix('/') {
                Some(i) => (i, true),
                None => (&r[..end], false),
            };
            let name = inner
                .split(|c: char| c.is_whitespace())
                .next()
                .unwrap_or("");
            if name.is_empty() {
                return Err("tag without a name".into());
            }
            let el = Element::new(name);
            if self_closing {
                attach(&mut stack, &mut root, el)?;
            } else {
                stack.push(el);
            }
            rest = &r[end + 1..];
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let text = &rest[..end];
            match stack.last_mut() {
                Some(top) => top.text.push_str(text),
                None if text.trim().is_empty() => {}
                None => return Err("text outside the root element".into()),
            }
            rest = &rest[end..];
        }
    }
    if let Some(open) = stack.last() {
        return Err(format!("`<{}>` is never closed", open.name));
    }
    root.ok_or_else(|| "no root element".into())
}

/// Index of the `>` that ends a start tag (quoted attribute values may
/// contain `>`).
fn tag_end(s: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

/// Decode `&lt; &gt; &amp; &quot; &apos;` and numeric character references.
/// These are the entities of both XML and Delphi's
/// `TNetEncoding.HTML.Decode`. Unknown entities are kept as they are.
pub(super) fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        let decoded = after.find(';').and_then(|semi| {
            let ent = &after[..semi];
            let ch = match ent {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => {
                    let num = ent.strip_prefix('#')?;
                    let code = match num.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                        None => num.parse::<u32>().ok()?,
                    };
                    char::from_u32(code)
                }
            };
            ch.map(|c| (c, semi))
        });
        match decoded {
            Some((c, semi)) => {
                out.push(c);
                rest = &after[semi + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cdata_text_and_empty_elements() {
        let xml = "\u{feff}<?xml version=\"1.0\"?>\n<!-- c --><Layout a=\"x>y\">\n \
                   <Name>\n  <![CDATA[ Pro&amp;bhat ]]>\n </Name>\n <Plain> a &lt; b </Plain>\n \
                   <Empty/><Blank></Blank>\n</Layout>";
        let root = parse(xml).unwrap();
        assert_eq!(root.name, "Layout");
        assert_eq!(root.child("Name").unwrap().value(), " Pro&amp;bhat ");
        assert_eq!(root.child("Plain").unwrap().value(), "a < b");
        assert_eq!(root.child("Empty").unwrap().value(), "");
        assert_eq!(root.child("Blank").unwrap().value(), "");
    }

    #[test]
    fn rejects_broken_xml() {
        assert!(parse("<a><b></a>").is_err());
        assert!(parse("<a>").is_err());
        assert!(parse("<a/><b/>").is_err());
        assert!(parse("<a><![CDATA[x</a>").is_err());
    }

    #[test]
    fn decodes_entities() {
        assert_eq!(decode_entities("&apos;&quot;&lt;&gt;&amp;"), "'\"<>&");
        assert_eq!(decode_entities("&#2453;&#x9BE;"), "কা");
        assert_eq!(
            decode_entities("a & b &nbsp; &#xZZ;"),
            "a & b &nbsp; &#xZZ;"
        );
    }
}
