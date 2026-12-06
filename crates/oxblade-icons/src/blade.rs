//! Register Blade Icons helpers and components with an oxblade environment.

use std::sync::Arc;

use oxblade::attributes::{AttributeBag, AttributeValue};
use oxblade::engine::EnvironmentBuilder;
use oxblade::error::{Error, ErrorKind, Result};
use oxblade::extend::{ComponentContext, Output, PrefixComponentRender};
use oxblade::loader::Loader;
use oxblade::value::Value;

use crate::{AttrValue, Attributes, Icons};

/// Select which Blade Icons components are registered.
#[derive(Clone, Debug)]
pub struct Options {
    set_components: bool,
    icon_component: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            set_components: true,
            icon_component: Some("icon".into()),
        }
    }
}

impl Options {
    /// Enable both the generic icon component and set prefix components.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set whether to register the per-set prefix components.
    pub fn set_components(mut self, enabled: bool) -> Self {
        self.set_components = enabled;
        self
    }

    /// Set the generic component tag without its `x-` prefix.
    ///
    /// Pass `None` to omit the generic component.
    pub fn icon_component(mut self, alias: Option<&str>) -> Self {
        self.icon_component = alias.map(str::to_owned);
        self
    }
}

/// Register `svg()`, `@svg`, `<x-icon>`, and one prefix handler per set.
///
/// # Errors
///
/// Returns the oxblade error if directive registration fails.
pub fn register<L: Loader>(
    builder: EnvironmentBuilder<L>,
    icons: Arc<Icons>,
) -> Result<EnvironmentBuilder<L>> {
    register_with(builder, icons, &Options::default())
}

/// Register the template extensions with custom component options.
///
/// # Errors
///
/// Returns the oxblade error if directive registration fails.
pub fn register_with<L: Loader>(
    mut builder: EnvironmentBuilder<L>,
    icons: Arc<Icons>,
    options: &Options,
) -> Result<EnvironmentBuilder<L>> {
    let helper_icons = icons.clone();
    let directive_icons = icons.clone();
    builder = builder
        .helper(
            "svg",
            Arc::new(move |args| helper(&helper_icons, args).map(Value::html)),
        )
        .directive_fn("svg", move |args, out, _| {
            out.raw(&helper(&directive_icons, args.values())?)
        })?;
    if let Some(alias) = &options.icon_component {
        builder = builder
            .component_service(icons.clone())
            .component_namespace("oxblade-icons", [Icon::OXBLADE_COMPONENT])
            .alias_component("oxblade-icons::icon", alias);
    }
    if options.set_components {
        for set in icons.sets().filter(|set| !set.prefix().is_empty()) {
            let prefix = set.prefix().to_owned();
            let registry = icons.clone();
            builder = builder.component_prefix(prefix.clone(), move |_, suffix, cx, out| {
                let (class, attrs) = component_arguments(cx.attributes())?;
                let svg = registry
                    .svg_exact(&prefix, suffix, &class, attrs)
                    .map_err(render_error)?;
                out.raw(&svg.to_html())?;
                Ok(PrefixComponentRender::Direct)
            });
        }
    }
    Ok(builder)
}

fn render_error(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::Render, error.to_string(), None)
}

fn helper(icons: &Icons, args: &[Value<'_>]) -> Result<String> {
    let Some((name, args)) = args.split_first() else {
        return Err(render_error("svg expects an icon name"));
    };
    let name = text(name).ok_or_else(|| render_error("svg expects an icon name"))?;
    let svg = match args {
        [] => icons.icon(name),
        [argument] => match text(argument) {
            Some(class) => icons.svg(name, class, Attributes::new()),
            None => icons.svg_with(name, attributes_from(argument)?),
        },
        [class, values] => {
            let class = text(class).ok_or_else(|| render_error("svg expects a class string"))?;
            icons.svg(name, class, attributes_from(values)?)
        }
        _ => {
            return Err(render_error(
                "svg expects a class string or attributes after the icon name",
            ));
        }
    };
    Ok(svg.map_err(render_error)?.to_html())
}

fn text<'a>(value: &'a Value<'_>) -> Option<&'a str> {
    match value {
        Value::Html(value) => Some(value),
        value => value.as_str(),
    }
}

fn attributes_from(values: &Value<'_>) -> Result<Attributes> {
    values
        .entries(256)?
        .into_iter()
        .try_fold(Attributes::new(), |bag, (key, value)| {
            let key = key.display()?;
            let integer_key = matches!(key.parse::<i64>(), Ok(index) if index.to_string() == key);
            let value = match value.scalar() {
                Value::Null | Value::Map(_) | Value::List(_) => {
                    return Err(render_error(format!("invalid value for attribute {key:?}")));
                }
                Value::Bool(value) => AttrValue::Bool(value),
                // Blade's HTML marker also covers escaped text from e().
                Value::Html(html) => AttrValue::Text(html.into_owned()),
                value => value.display()?.into(),
            };
            if integer_key {
                match value {
                    AttrValue::Text(flag) | AttrValue::Trusted(flag) => Ok(bag.flag(flag)),
                    AttrValue::Bool(_) => Err(render_error("a bare attribute must have a name")),
                }
            } else {
                Ok(bag.set(key, value))
            }
        })
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Icon {
    name: String,
}

#[oxblade::component("icon")]
impl Icon {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let icons = cx.service::<Arc<Icons>>()?;
        let (class, attrs) = component_arguments(cx.attributes())?;
        let svg = icons.svg(&self.name, &class, attrs).map_err(render_error)?;
        out.raw(&svg.to_html())
    }
}

fn component_arguments(bag: &AttributeBag) -> Result<(String, Attributes)> {
    let mut attrs = Attributes::new();
    let mut class = String::new();
    for (key, value) in bag.all() {
        let value =
            convert(value).ok_or_else(|| render_error(format!("invalid value for attribute {key:?}")))?;
        if key == "class" {
            class = match value {
                AttrValue::Text(text) | AttrValue::Trusted(text) => text,
                AttrValue::Bool(true) => "1".into(),
                AttrValue::Bool(false) => String::new(),
            };
        } else {
            attrs = attrs.set(key, value);
        }
    }
    Ok((class, attrs))
}

fn convert(value: &AttributeValue) -> Option<AttrValue> {
    Some(match value {
        AttributeValue::Text(text) | AttributeValue::Stringable(text) | AttributeValue::Html(text) => {
            AttrValue::Text(text.clone())
        }
        AttributeValue::Bool(value) => (*value).into(),
        AttributeValue::Integer(value) => (*value).into(),
        AttributeValue::Float(value) => value.to_string().into(),
        AttributeValue::Escapable { text, .. } => text.clone().into(),
        AttributeValue::Prepended(value) => return convert(value),
        _ => return None,
    })
}
