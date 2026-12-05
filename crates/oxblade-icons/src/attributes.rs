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
        let mut contents = self.contents.clone();
        if let Some(title) = title {
            attributes.insert("role".into(), "img".into());
            contents = titles(&contents, title);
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
        contents.replace("<svg", &opening)
    }
}

impl fmt::Display for Svg {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.to_html())
    }
}

fn titles(mut source: &str, value: &AttrValue) -> String {
    let mut out = String::with_capacity(source.len());
    while let Some(start) = source.find("<svg") {
        let Some(end) = source[start..].find('>') else {
            break;
        };
        let end = start + end + 1;
        out.push_str(&source[..end]);
        out.push_str("<title>");
        if let AttrValue::Trusted(title) = value {
            replacement(&mut out, title, &source[start..end]);
        } else {
            out.push_str(&value.as_str().replace('<', "&lt;").replace('>', "&gt;"));
        }
        out.push_str("</title>");
        source = &source[end..];
    }
    out.push_str(source);
    out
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
