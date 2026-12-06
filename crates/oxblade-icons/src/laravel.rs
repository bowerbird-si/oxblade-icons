//! Register Blade Icons from a Laravel for Rust service provider.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use ::laravel::config::{Config, Env};
use ::laravel::container::{Container, Registrar};
use ::laravel::embed::Embedded;
use ::laravel::foundation::ServiceProvider;
use oxblade::error::{Error as BladeError, ErrorKind};
use oxblade_laravel::try_register_blade_extensions;

use crate::{Attributes, Error, IconSet, Icons, blade};

mod commands;

/// Per-set overrides corresponding to Blade Icons' set configuration.
#[derive(Clone, Debug, Default)]
pub struct SetConfig {
    /// Override the set's default class.
    pub class: Option<String>,
    /// Override the set's default attributes.
    pub attributes: Option<Attributes>,
    /// Override the set's fallback. An empty value disables it.
    pub fallback: Option<String>,
}

/// Laravel configuration for the icon registry and template registrations.
///
/// Add settings to the application's `Config` before it boots. If no explicit
/// section is set, `ICONS_CLASS` and `ICONS_FALLBACK` supply the defaults.
#[derive(Clone, Debug, Default)]
pub struct IconsConfig {
    /// Default class for all icons.
    pub class: String,
    /// Default attributes for all icons.
    pub attributes: Attributes,
    /// Fallback icon name, including its set prefix.
    pub fallback: Option<String>,
    /// Per-set defaults keyed by set name.
    pub sets: BTreeMap<String, SetConfig>,
    /// Which component tags are installed.
    pub components: blade::Options,
}

/// Supplies one icon registry to Laravel and registers its Blade extensions.
///
/// Add this provider and `oxblade_laravel::BladeServiceProvider` to the app.
/// No application-side engine extension is needed.
#[derive(Default)]
pub struct IconsServiceProvider {
    sets: Vec<IconSet>,
    built: Arc<OnceLock<Result<Arc<Icons>, Error>>>,
}

impl IconsServiceProvider {
    /// Prepare a provider with no icon sets.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a named icon set.
    pub fn set(mut self, set: IconSet) -> Self {
        self.sets.push(set);
        self
    }

    /// Register a collection of named icon sets.
    pub fn sets(mut self, sets: impl IntoIterator<Item = IconSet>) -> Self {
        self.sets.extend(sets);
        self
    }
}

impl ServiceProvider for IconsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        if config.get::<IconsConfig>().is_none() {
            config.set(IconsConfig {
                class: env.get("ICONS_CLASS").unwrap_or_default(),
                fallback: env.get("ICONS_FALLBACK"),
                ..IconsConfig::default()
            });
        }
        let sets = self.sets.clone();
        let built = self.built.clone();
        try_register_blade_extensions(config, move |builder, config| {
            let config = config.get::<IconsConfig>().cloned().unwrap_or_default();
            let icons = built
                .get_or_init(|| build(&sets, &config))
                .as_ref()
                .map_err(|error| BladeError::new(ErrorKind::Render, error.to_string(), None))?;
            blade::register_with(builder, icons.clone(), &config.components)
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.commands().add::<commands::List>();
        app.commands().add::<commands::Licences>();
        app.commands().add::<commands::Check>();
        let config = app.config().get::<IconsConfig>().cloned().unwrap_or_default();
        if let Ok(icons) = self.built.get_or_init(|| build(&self.sets, &config)) {
            app.instance_as(icons.clone());
        }
    }

    async fn boot(&self, app: &Container) -> ::laravel::Result<()> {
        let config = app.config().get::<IconsConfig>().cloned().unwrap_or_default();
        self.built
            .get_or_init(|| build(&self.sets, &config))
            .as_ref()
            .map(|_| ())
            .map_err(|error| std::io::Error::other(error.to_string()).into())
    }
}

fn build(sets: &[IconSet], config: &IconsConfig) -> Result<Arc<Icons>, Error> {
    let mut builder = Icons::builder()
        .class(&config.class)
        .attributes(config.attributes.clone());
    if let Some(fallback) = &config.fallback {
        builder = builder.fallback(fallback);
    }
    let sets = sets.iter().cloned().map(|mut set| {
        if let Some(overrides) = config.sets.get(set.name()) {
            if let Some(class) = &overrides.class {
                set = set.class(class);
            }
            if let Some(attrs) = &overrides.attributes {
                set = set.attributes(attrs.clone());
            }
            if let Some(fallback) = &overrides.fallback {
                set = set.fallback(fallback);
            }
        }
        set
    });
    builder.sets(sets).build().map(Arc::new)
}

/// Register a directory of trusted custom icons embedded with `laravel::embed!`.
///
/// The framework's stable embedded-directory API supports lookups but does not
/// enumerate paths. Use a generated static set when you also need a catalogue.
pub fn embedded_set(name: impl Into<String>, prefix: impl Into<String>, folder: Embedded) -> IconSet {
    IconSet::from_lookup(name, prefix, move |key| {
        folder
            .get(&format!("{key}.svg"))
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
            .map(Into::into)
    })
}
