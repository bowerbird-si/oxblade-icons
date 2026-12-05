//! Inline SVG rendering, following `blade-ui-kit/blade-icons` 1.11.0.
//!
//! Icon sources contain trusted SVG markup. Request data can select icon names and
//! supply plain attribute values, but must not supply SVG markup or attribute keys.

#![forbid(unsafe_code)]

mod attributes;
mod registry;

#[cfg(feature = "blade")]
pub mod blade;

#[cfg(feature = "laravel")]
pub mod laravel;

pub use attributes::{AttrValue, Attributes, Svg, Trusted};
pub use registry::{IconSet, Icons, IconsBuilder, Notice};

use std::fmt;

/// A failed lookup, invalid icon configuration, or unsupported attribute.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An icon or its fallback could not be found.
    NotFound(String),
    /// An icon name is not a safe relative lookup key.
    InvalidName(String),
    /// An attribute name is invalid or would register a script handler.
    InvalidAttribute(String),
    /// The source is not a supported SVG document for inline interpolation.
    InvalidSvg(String),
    /// A set or its prefix is already registered.
    DuplicateSet(String),
    /// A configured fallback does not resolve to an icon.
    UnknownFallback(String),
    /// Deferred SVG markup needs a Blade rendering stack and is not supported.
    Deferred,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(name) => write!(out, "icon {name:?} not found"),
            Self::InvalidName(name) => write!(out, "invalid icon name {name:?}"),
            Self::InvalidAttribute(name) => write!(out, "invalid SVG attribute {name:?}"),
            Self::InvalidSvg(name) => write!(out, "unsupported inline SVG source for {name:?}"),
            Self::DuplicateSet(name) => write!(out, "duplicate icon set or prefix {name:?}"),
            Self::UnknownFallback(name) => write!(out, "unknown fallback icon {name:?}"),
            Self::Deferred => out.write_str("deferred icons are not supported"),
        }
    }
}

impl std::error::Error for Error {}

/// The result of an icon operation.
pub type Result<T> = std::result::Result<T, Error>;

/// Convert a generated `oxblade-*` data crate into a registered icon set.
///
/// Pass the crate's Rust identifier, for example `icon_set!(oxblade_lucide)`.
/// The macro checks the data format at compile time. No data crate depends on
/// the renderer, and the renderer does not select a set unless you register it.
#[macro_export]
macro_rules! icon_set {
    ($crate_name:path) => {{
        use $crate_name as __oxblade_icon_data;
        const _: () = assert!(
            __oxblade_icon_data::FORMAT == 1,
            "unsupported oxblade icon data format"
        );
        $crate::IconSet::from_static(
            __oxblade_icon_data::NAME,
            __oxblade_icon_data::PREFIX,
            __oxblade_icon_data::ICONS,
        )
        .source(__oxblade_icon_data::SOURCE)
        .notice($crate::Notice {
            title: __oxblade_icon_data::SOURCE,
            spdx: __oxblade_icon_data::LICENSE,
            text: __oxblade_icon_data::NOTICE,
        })
    }};
}
