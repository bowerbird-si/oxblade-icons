use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::attributes::{clean_svg, trim_php};
use crate::{Attributes, Error, Result, Svg};

type Lookup = dyn Fn(&str) -> Option<Cow<'static, str>> + Send + Sync;

#[derive(Clone)]
enum Source {
    Static(&'static [(&'static str, &'static str)]),
    Lookup(Arc<Lookup>),
}

impl Source {
    fn get(&self, key: &str) -> Option<Cow<'static, str>> {
        match self {
            Self::Static(icons) => icons
                .binary_search_by_key(&key, |(name, _)| name)
                .ok()
                .map(|index| Cow::Borrowed(icons[index].1)),
            Self::Lookup(get) => get(key),
        }
    }
}

/// A notice for an icon set or its upstream wrapper.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Notice {
    /// Source credited by this notice.
    pub title: &'static str,
    /// SPDX licence identifier.
    pub spdx: &'static str,
    /// Complete legal notice.
    pub text: &'static str,
}

/// One registered Blade Icons set, with optional class, attributes and fallback.
///
/// Sources are trusted markup. Do not construct a set from uploaded SVGs unless
/// you have independently validated that the SVGs are safe to inline.
#[derive(Clone)]
pub struct IconSet {
    name: String,
    prefix: String,
    class: String,
    attributes: Attributes,
    fallback: Option<String>,
    notices: Vec<Notice>,
    source: Source,
    provenance: Option<&'static str>,
}

impl IconSet {
    fn new(name: String, prefix: String, source: Source) -> Self {
        Self {
            name,
            prefix,
            class: String::new(),
            attributes: Attributes::new(),
            fallback: None,
            notices: Vec::new(),
            source,
            provenance: None,
        }
    }

    /// Register trusted SVGs from a slice sorted by lookup key.
    ///
    /// Write subfolders as slash-separated keys, for example `flags/be`.
    /// Render them with dot names, for example `brand-flags.be`.
    pub fn from_static(
        name: impl Into<String>,
        prefix: impl Into<String>,
        icons: &'static [(&'static str, &'static str)],
    ) -> Self {
        Self::new(name.into(), prefix.into(), Source::Static(icons))
    }

    /// Register a caller-supplied lookup for trusted SVGs.
    ///
    /// The callback receives a relative key with forward slashes for subfolders.
    pub fn from_lookup(
        name: impl Into<String>,
        prefix: impl Into<String>,
        get: impl Fn(&str) -> Option<Cow<'static, str>> + Send + Sync + 'static,
    ) -> Self {
        Self::new(name.into(), prefix.into(), Source::Lookup(Arc::new(get)))
    }

    /// Set default classes for this set.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    /// Set default attributes for this set.
    pub fn attributes(mut self, attributes: Attributes) -> Self {
        self.attributes = attributes;
        self
    }

    /// Set the fallback name within this set, without its set prefix.
    pub fn fallback(mut self, name: impl Into<String>) -> Self {
        let name = name.into();
        self.fallback = (!name.is_empty()).then_some(name);
        self
    }

    /// Attach an upstream licence notice.
    pub fn notice(mut self, notice: Notice) -> Self {
        self.notices.push(notice);
        self
    }

    /// Record the set's upstream source and version.
    pub fn source(mut self, source: &'static str) -> Self {
        self.provenance = Some(source);
        self
    }

    /// Return the recorded upstream source and version.
    pub fn provenance(&self) -> Option<&'static str> {
        self.provenance
    }

    /// The configuration key, for example `heroicons` or `default`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The render name prefix, for example `heroicon`.
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Enumerate static lookup keys. Callback-based sets do not enumerate.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        let keys = match self.source {
            Source::Static(icons) => icons,
            Source::Lookup(_) => &[],
        };
        keys.iter().map(|(key, _)| *key)
    }

    fn get(&self, name: &str) -> Result<Option<Cow<'static, str>>> {
        let path = lookup_key(name)?;
        Ok(self.source.get(&path))
    }
}

/// Build an icon registry with defaults, like Blade Icons' Factory configuration.
#[derive(Default)]
pub struct IconsBuilder {
    sets: Vec<IconSet>,
    class: String,
    attributes: Attributes,
    fallback: Option<String>,
}

impl IconsBuilder {
    /// Register one icon set.
    pub fn set(mut self, set: IconSet) -> Self {
        self.sets.push(set);
        self
    }

    /// Register several icon sets in order.
    pub fn sets(mut self, sets: impl IntoIterator<Item = IconSet>) -> Self {
        self.sets.extend(sets);
        self
    }

    /// Set the global default class.
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    /// Set global default attributes.
    pub fn attributes(mut self, attributes: Attributes) -> Self {
        self.attributes = attributes;
        self
    }

    /// Set the global fallback, for example `lucide-circle-help`.
    pub fn fallback(mut self, name: impl Into<String>) -> Self {
        let name = name.into();
        self.fallback = (!name.is_empty() && name != "0").then_some(name);
        self
    }

    /// Validate the prefixes and build the registry.
    pub fn build(self) -> Result<Icons> {
        let mut names = BTreeSet::new();
        let mut prefixes = BTreeSet::new();
        for set in &self.sets {
            if !valid_part(&set.name) {
                return Err(Error::InvalidName(set.name.clone()));
            }
            if !set.prefix.is_empty() && !valid_part(&set.prefix) {
                return Err(Error::InvalidName(set.prefix.clone()));
            }
            if !names.insert(&set.name) || !prefixes.insert(&set.prefix) {
                return Err(Error::DuplicateSet(set.name.clone()));
            }
            if let Some(name) = &set.fallback
                && set.get(name)?.is_none()
            {
                return Err(Error::UnknownFallback(name.clone()));
            }
        }
        let icons = Icons {
            sets: self.sets,
            class: self.class,
            attributes: self.attributes,
            fallback: self.fallback,
        };
        // Require an exact fallback to avoid PHP's unbounded fallback recursion.
        if let Some(name) = &icons.fallback
            && !icons.has(name)
        {
            return Err(Error::UnknownFallback(name.clone()));
        }
        Ok(icons)
    }
}

/// A configured icon renderer, equivalent to Blade Icons' `Factory`.
#[derive(Clone)]
pub struct Icons {
    sets: Vec<IconSet>,
    class: String,
    attributes: Attributes,
    fallback: Option<String>,
}

impl Icons {
    /// Start configuring a renderer.
    pub fn builder() -> IconsBuilder {
        IconsBuilder::default()
    }

    /// Resolve and prepare an icon, equivalent to PHP's `svg($name, $class, $attributes)`.
    pub fn svg(&self, name: &str, class: &str, attributes: Attributes) -> Result<Svg> {
        let (set, icon) = self.resolve(name)?;
        if let Some(set) = set {
            if let Some(svg) = set.get(icon)? {
                return self.prepare(set, icon, &svg, class, attributes);
            }
            if let Some(fallback) = &set.fallback
                && let Some(svg) = set.get(fallback)?
            {
                return self.prepare(set, fallback, &svg, class, attributes);
            }
        }
        if let Some(fallback) = &self.fallback {
            let (set, icon) = self.resolve(fallback)?;
            if let Some(set) = set
                && let Some(svg) = set.get(icon)?
            {
                return self.prepare(set, icon, &svg, class, attributes);
            }
        }
        Err(Error::NotFound(name.into()))
    }

    /// Render an icon from the set with the given prefix, like Blade Icons'
    /// `<x-{prefix}-{icon}>` component.
    ///
    /// Pass the set prefix and the icon name separately to disambiguate overlapping
    /// prefixes. Global and set defaults apply. If the set or icon is missing,
    /// this returns [`Error::NotFound`] without trying fallbacks.
    ///
    /// ```
    /// use oxblade_icons::{Attributes, IconSet, Icons};
    ///
    /// let icons = Icons::builder()
    ///     .set(IconSet::from_static("demo", "demo", &[("dot", "<svg><circle/></svg>")]))
    ///     .build()?;
    /// let svg = icons.svg_exact("demo", "dot", "size-4", Attributes::new())?;
    /// assert_eq!(svg.name(), "dot");
    /// # Ok::<(), oxblade_icons::Error>(())
    /// ```
    pub fn svg_exact(&self, prefix: &str, icon: &str, class: &str, attributes: Attributes) -> Result<Svg> {
        if let Some(set) = self.sets.iter().find(|set| set.prefix == prefix)
            && let Some(svg) = set.get(icon)?
        {
            return self.prepare(set, icon, &svg, class, attributes);
        }
        Err(Error::NotFound(format!("{prefix}-{icon}")))
    }

    /// Prepare an icon with an attribute bag as the second argument.
    pub fn svg_with(&self, name: &str, attributes: Attributes) -> Result<Svg> {
        self.svg(name, "", attributes)
    }

    /// Prepare an icon without per-call defaults, like `svg($name)`.
    pub fn icon(&self, name: &str) -> Result<Svg> {
        self.svg_with(name, Attributes::new())
    }

    /// Return whether a name resolves exactly. Fallbacks do not count.
    pub fn has(&self, name: &str) -> bool {
        self.resolve(name)
            .is_ok_and(|(set, icon)| set.is_some_and(|set| set.get(icon).is_ok_and(|svg| svg.is_some())))
    }

    /// Return the registered sets in registration order.
    pub fn sets(&self) -> impl Iterator<Item = &IconSet> {
        self.sets.iter()
    }

    /// Enumerate the static lookup keys associated with a prefix.
    pub fn names<'a>(&'a self, prefix: &str) -> impl Iterator<Item = &'a str> + 'a {
        self.sets
            .iter()
            .find(|set| set.prefix == prefix)
            .into_iter()
            .flat_map(IconSet::keys)
    }

    /// Return the registered sets' notices, skipping duplicates.
    pub fn notices(&self) -> impl Iterator<Item = &Notice> {
        let mut seen = BTreeSet::new();
        self.sets
            .iter()
            .flat_map(|set| set.notices.iter())
            .filter(move |notice| seen.insert((notice.title, notice.spdx, notice.text)))
    }

    fn resolve<'a>(&self, name: &'a str) -> Result<(Option<&IconSet>, &'a str)> {
        lookup_key(name)?;
        let matched = self
            .sets
            .iter()
            .filter_map(|set| {
                let tail = name.strip_prefix(&set.prefix)?.strip_prefix('-')?;
                (!tail.is_empty()).then_some((set, tail))
            })
            .max_by_key(|(set, _)| set.prefix.len());
        if let Some((set, icon)) = matched {
            return Ok((Some(set), icon));
        }
        if let Some(set) = self.sets.iter().find(|set| set.prefix == name) {
            return Ok((Some(set), name));
        }
        Ok((self.sets.iter().find(|set| set.name == "default"), name))
    }

    fn prepare(
        &self,
        set: &IconSet,
        name: &str,
        svg: &str,
        class: &str,
        mut attributes: Attributes,
    ) -> Result<Svg> {
        if attributes.get("class").is_none() {
            let defaults = format!("{} {}", self.class, set.class);
            let combined = format!("{} {class}", trim_php(&defaults));
            let combined = trim_php(&combined);
            if !combined.is_empty() && combined != "0" {
                attributes = attributes.set("class", combined);
            }
        }
        let mut merged = self.attributes.clone();
        merged.merge(set.attributes.clone());
        merged.merge(attributes);
        Svg::new(name.into(), clean_svg(svg).into(), merged)
    }
}

fn valid_part(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn lookup_key(name: &str) -> Result<Cow<'_, str>> {
    if !name.split('.').all(valid_part) {
        return Err(Error::InvalidName(name.into()));
    }
    if name.contains('.') {
        Ok(Cow::Owned(name.replace('.', "/")))
    } else {
        Ok(Cow::Borrowed(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_exact_selects_the_given_prefix_when_prefixes_overlap() -> Result<()> {
        let icons = Icons::builder()
            .set(IconSet::from_static(
                "solid",
                "fas",
                &[("circle-check", "<svg><circle/></svg>")],
            ))
            .set(IconSet::from_static(
                "circle",
                "fas-circle",
                &[("check", "<svg><path/></svg>")],
            ))
            .build()?;

        let solid = icons.svg_exact("fas", "circle-check", "", Attributes::new())?;
        let circle = icons.svg_exact("fas-circle", "check", "", Attributes::new())?;
        assert_eq!(solid.contents(), "<svg><circle/></svg>");
        assert_eq!(circle.contents(), "<svg><path/></svg>");
        Ok(())
    }

    #[test]
    fn svg_exact_skips_set_and_global_fallbacks() -> Result<()> {
        let icons = Icons::builder()
            .set(
                IconSet::from_static(
                    "solid",
                    "fas",
                    &[("backup", "<svg/>"), ("bad", "<script>alert(1)</script>")],
                )
                .fallback("backup"),
            )
            .set(IconSet::from_static(
                "circle",
                "fas-circle",
                &[("check", "<svg/>")],
            ))
            .fallback("fas-backup")
            .build()?;

        for prefix in ["fas", "fas-circle"] {
            let error = icons
                .svg_exact(prefix, "missing", "", Attributes::new())
                .unwrap_err();
            assert_eq!(error, Error::NotFound(format!("{prefix}-missing")));
        }

        let unregistered = icons
            .svg_exact("unknown", "backup", "", Attributes::new())
            .unwrap_err();
        assert_eq!(unregistered, Error::NotFound("unknown-backup".into()));

        let invalid_name = icons
            .svg_exact("fas", "../secret", "", Attributes::new())
            .unwrap_err();
        assert!(matches!(invalid_name, Error::InvalidName(_)));

        let invalid_svg = icons.svg_exact("fas", "bad", "", Attributes::new()).unwrap_err();
        assert!(matches!(invalid_svg, Error::InvalidSvg(_)));
        Ok(())
    }

    #[test]
    fn svg_exact_applies_global_and_set_defaults() -> Result<()> {
        let icons = Icons::builder()
            .class("global")
            .attributes(Attributes::new().set("data-global", "yes").size(16))
            .set(
                IconSet::from_static("solid", "fas", &[("check", "<svg/>")])
                    .class("solid")
                    .attributes(Attributes::new().set("data-set", "yes").set("width", 20)),
            )
            .build()?;

        let svg = icons.svg_exact("fas", "check", "call", Attributes::new().set("height", 24))?;
        assert_eq!(
            svg.attributes(),
            &Attributes::new()
                .set("data-global", "yes")
                .set("width", 20)
                .set("height", 24)
                .set("data-set", "yes")
                .set("class", "global solid call")
        );
        Ok(())
    }
}
