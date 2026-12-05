use std::fmt::{self, Write as _};

use crate::{Error, Result};

/// Mark an application-owned value as trusted for exact PHP rendering.
///
/// Never wrap text from a request, database field, or other untrusted source.
/// Use an ordinary string if it should be rendered as text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Trusted<T>(pub T);

/// A value accepted by the Blade Icons attribute bag.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AttrValue {
    /// Plain text, escaped where necessary in rendered SVG.
    Text(String),
    /// Application-owned markup using the PHP escaping rules.
    Trusted(String),
    /// PHP boolean coercion, `true` is `1` and `false` is empty.
    Bool(bool),
}

impl From<&str> for AttrValue {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<String> for AttrValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl<T: Into<String>> From<Trusted<T>> for AttrValue {
    fn from(value: Trusted<T>) -> Self {
        Self::Trusted(value.0.into())
    }
}

impl From<bool> for AttrValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

macro_rules! decimal {
    ($($kind:ty),+) => {$(
        impl From<$kind> for AttrValue {
            fn from(value: $kind) -> Self { Self::Text(value.to_string()) }
        }
    )+};
}
decimal!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

impl AttrValue {
    fn as_str(&self) -> &str {
        match self {
            Self::Text(s) | Self::Trusted(s) => s,
            Self::Bool(true) => "1",
            Self::Bool(false) => "",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Entry {
    Value(String, AttrValue),
    Flag(String),
}

/// An ordered Blade Icons attribute bag.
///
/// Set names in application code. A second value for a key replaces the first
/// without changing its position. Bare flags append in the order supplied.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Attributes(Vec<Entry>);

impl Attributes {
    /// Start an empty attribute bag, equivalent to PHP's `[]`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a named attribute, for example `Attributes::new().set("width", 24)`.
    pub fn set(mut self, name: impl Into<String>, value: impl Into<AttrValue>) -> Self {
        self.insert(name.into(), value.into());
        self
    }

    /// Append a bare flag, equivalent to a PHP array value without a key.
    pub fn flag(mut self, name: impl Into<String>) -> Self {
        self.0.push(Entry::Flag(name.into()));
        self
    }

    /// Remove a named value from the bag.
    pub fn without(mut self, name: &str) -> Self {
        self.0
            .retain(|entry| !matches!(entry, Entry::Value(key, _) if key == name));
        self
    }

    /// Set equal width and height in pixels.
    pub fn size(self, px: u32) -> Self {
        self.set("width", px).set("height", px)
    }

    /// Add a text label for an informative icon.
    pub fn label(self, label: &str) -> Self {
        self.set("role", "img").set("aria-label", label)
    }

    /// Hide a purely decorative icon from assistive technology.
    pub fn decorative(self) -> Self {
        self.set("aria-hidden", "true")
    }

    pub(crate) fn get(&self, name: &str) -> Option<&AttrValue> {
        self.0.iter().find_map(|entry| match entry {
            Entry::Value(key, value) if key == name => Some(value),
            _ => None,
        })
    }

    pub(crate) fn merge(&mut self, other: Self) {
        for entry in other.0 {
            match entry {
                Entry::Value(key, value) => self.insert(key, value),
                Entry::Flag(_) => self.0.push(entry),
            }
        }
    }

    fn insert(&mut self, key: String, value: AttrValue) {
        if let Some(Entry::Value(_, old)) = self
            .0
            .iter_mut()
            .find(|entry| matches!(entry, Entry::Value(name, _) if *name == key))
        {
            *old = value;
        } else {
            self.0.push(Entry::Value(key, value));
        }
    }

    fn validate(&self) -> Result<()> {
        for entry in &self.0 {
            match entry {
                Entry::Value(name, _) | Entry::Flag(name) => validate_name(name)?,
            }
        }
        Ok(())
    }
}

fn validate_name(name: &str) -> Result<()> {
    let mut bytes = name.bytes();
    let head = bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_');
    let all = bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b':' | b'.' | b'-'));
    if !head
        || !all
        || name
            .as_bytes()
            .get(..2)
            .is_some_and(|b| b.eq_ignore_ascii_case(b"on"))
    {
        return Err(Error::InvalidAttribute(name.into()));
    }
    Ok(())
}

pub(crate) fn trim_php(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0b'])
}

pub(crate) fn clean_svg(text: &str) -> &str {
    let text = trim_php(text);
    if let Some(xml) = text.strip_prefix("<?xml")
        && let Some((declaration, rest)) = xml.split_once("?>")
        && !declaration.is_empty()
        && !declaration.contains('\n')
    {
        return trim_php(rest);
    }
    text
}

/// A resolved SVG and its attributes, like Blade Icons' `Svg` value.
///
/// Rendering is pure. Calling `to_html` twice does not add a second title.
#[derive(Clone, Debug)]
pub struct Svg {
    name: String,
    contents: String,
    attributes: Attributes,
}

impl Svg {
    pub(crate) fn new(name: String, contents: String, mut attributes: Attributes) -> Result<Self> {
        match attributes.get("defer") {
            None | Some(AttrValue::Bool(false)) => {}
            Some(_) => return Err(Error::Deferred),
        }
        attributes = attributes.without("defer");
        attributes.validate()?;
        for entry in &mut attributes.0 {
            if let Entry::Value(_, AttrValue::Text(text) | AttrValue::Trusted(text)) = entry {
                *text = text.replace('"', "&quot;");
            }
        }
        Ok(Self {
            name,
            contents,
            attributes,
        })
    }

    /// Return the resolved icon's name without its set prefix.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the original SVG without injected attributes or title.
    pub fn contents(&self) -> &str {
        &self.contents
    }

    /// Return the prepared attributes, before adding any title role.
    pub fn attributes(&self) -> &Attributes {
        &self.attributes
    }

    /// Set one fluent attribute, like `svg(...)->width(24)` in PHP.
    ///
    /// Pass an explicit SVG attribute name. Plain text stays quoted, while
    /// trusted values follow the PHP fluent method's verbatim behavior.
    pub fn attr(mut self, name: &str, value: impl Into<AttrValue>) -> Result<Self> {
        validate_name(name)?;
        let value = match value.into() {
            AttrValue::Text(text) => AttrValue::Text(text.replace('"', "&quot;")),
            value => value,
        };
        self.attributes.insert(name.into(), value);
        Ok(self)
    }

    /// Add a bare flag, like a PHP fluent method called without a value.
    pub fn flag(mut self, name: &str) -> Result<Self> {
        validate_name(name)?;
        self.attributes = self.attributes.flag(name);
        Ok(self)
    }

    /// Render as inline SVG markup, equivalent to PHP's `toHtml()`.
    pub fn to_html(&self) -> String {
        let title = self.attributes.get("title");
        let mut attributes = self.attributes.clone();
        if title.is_some() {
            attributes.insert("role".into(), "img".into());
        }
        let mut opening = String::from("<svg");
        for entry in attributes.0 {
            match entry {
                Entry::Value(key, value) => {
                    let _ = write!(opening, " {key}=\"{}\"", value.as_str());
                }
                Entry::Flag(name) => {
                    opening.push(' ');
                    opening.push_str(&name);
                }
            }
        }
        render_svg(&self.contents, &opening, title)
    }
}

impl fmt::Display for Svg {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.to_html())
    }
}

// Preserve source bytes, but only inject values at real SVG opening tags. A
// quoted > does not end a tag, and comments and CDATA are never insertion sites.
fn render_svg(source: &str, opening: &str, title: Option<&AttrValue>) -> String {
    let title_text = title.map(|v| v.as_str().replace('<', "&lt;").replace('>', "&gt;"));
    let mut out = String::with_capacity(source.len());
    let mut cursor = 0;
    let mut written = 0;
    let mut inert = Vec::<&str>::new();
    while let Some(offset) = source[cursor..].find('<') {
        let start = cursor + offset;
        let rest = &source[start..];
        if let Some((head, tail)) = [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>")]
            .into_iter()
            .find(|(head, _)| rest.starts_with(head))
        {
            let Some(end) = rest[head.len()..].find(tail) else {
                break;
            };
            cursor = start + head.len() + end + tail.len();
            continue;
        }
        // Do not transform documents containing declarations (including DTDs).
        if rest.starts_with("<!") {
            return source.to_owned();
        }
        let closing = rest.starts_with("</");
        let name_start = usize::from(closing) + 1;
        let name_len = rest[name_start..]
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b':' | b'-' | b'.'))
            .count();
        let name_end = name_start + name_len;
        if name_len == 0 {
            cursor = start + name_start;
            continue;
        }
        let name = &rest[name_start..name_end];
        let Some(end) = end_of_tag(rest, name_end) else {
            break;
        };
        cursor = start + end + 1;
        let self_closing = rest[..end].ends_with('/');
        if closing {
            if inert
                .last()
                .is_some_and(|active| active.eq_ignore_ascii_case(name))
            {
                inert.pop();
            }
            continue;
        }
        if !self_closing && inert_element(name) {
            inert.push(name);
            continue;
        }
        let tag_delimiter = rest
            .as_bytes()
            .get(name_end)
            .is_some_and(|byte| byte.is_ascii_whitespace() || matches!(byte, b'/' | b'>'));
        if !inert.is_empty() || name != "svg" || !tag_delimiter {
            continue;
        }
        let after_name = &rest[name_end..=end];
        out.push_str(&source[written..start]);
        let opening_start = out.len();
        out.push_str(opening);
        if self_closing && title.is_some() {
            out.push_str(&after_name[..after_name.len() - 2]);
            out.push('>');
        } else {
            out.push_str(after_name);
        }
        let opening_end = out.len();
        if let Some(title) = title {
            out.push_str("<title>");
            if let AttrValue::Trusted(text) = title {
                let tag = out[opening_start..opening_end].to_owned();
                replacement(&mut out, text, &tag);
            } else if let Some(text) = &title_text {
                out.push_str(text);
            }
            out.push_str("</title>");
            if self_closing {
                out.push_str("</svg>");
            }
        }
        written = cursor;
    }
    out.push_str(&source[written..]);
    out
}

fn end_of_tag(text: &str, start: usize) -> Option<usize> {
    let mut quote = None;
    for (offset, byte) in text.as_bytes()[start..].iter().copied().enumerate() {
        match (quote, byte) {
            (Some(current), b) if current == b => quote = None,
            (None, b'\'' | b'"') => quote = Some(byte),
            (None, b'>') => return Some(start + offset),
            (None, b'<') => return None,
            _ => {}
        }
    }
    None
}

fn inert_element(name: &str) -> bool {
    [
        "foreignObject",
        "title",
        "desc",
        "script",
        "style",
        "textarea",
        "xmp",
        "iframe",
        "noembed",
        "noframes",
        "plaintext",
    ]
    .iter()
    .any(|element| element.eq_ignore_ascii_case(name))
}

// PHP preg_replace interprets a zero backreference as the matched opening tag.
// There are no capture groups, so references 1 through 99 expand to nothing.
fn replacement(out: &mut String, text: &str, matched: &str) {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let first = chars.peek().copied();
        if c == '\\' && matches!(first, Some('\\' | '$')) {
            if let Some(escaped) = chars.next() {
                out.push(escaped);
            }
        } else if matches!(c, '$' | '\\') && first.is_some_and(|c| c.is_ascii_digit()) {
            let zero = chars.next() == Some('0');
            let zero = if chars.peek().is_some_and(|c| c.is_ascii_digit()) {
                (chars.next() == Some('0')) && zero
            } else {
                zero
            };
            if zero {
                out.push_str(matched);
            }
        } else if c == '$' && first == Some('{') {
            let mut probe = chars.clone();
            probe.next();
            if let Some(d) = probe.next().filter(char::is_ascii_digit) {
                let mut zero = d == '0';
                if probe.peek().is_some_and(|c| c.is_ascii_digit()) {
                    zero &= probe.next() == Some('0');
                }
                if probe.next() == Some('}') {
                    chars = probe;
                    if zero {
                        out.push_str(matched);
                    }
                    continue;
                }
            }
            out.push(c);
        } else {
            out.push(c);
        }
    }
}
