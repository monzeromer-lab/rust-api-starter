use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use fluent::{FluentArgs, FluentResource};
use fluent_bundle::bundle::FluentBundle;
use intl_memoizer::concurrent::IntlLangMemoizer;
use unic_langid::LanguageIdentifier;

type ConcurrentBundle = FluentBundle<FluentResource, IntlLangMemoizer>;

/// Errors returned while loading Fluent translation resources from disk.
#[derive(Debug, thiserror::Error)]
pub enum I18nError {
    #[error("i18n directory not found: {0}")]
    DirNotFound(PathBuf),

    #[error("i18n io error: {0}")]
    Io(#[from] io::Error),

    #[error("failed to parse Fluent file {path}: {message}")]
    Parse { path: PathBuf, message: String },

    #[error("no translations loaded for required locale: {0}")]
    MissingLocale(LanguageIdentifier),
}

/// In-memory registry of compiled Fluent bundles keyed by locale.
///
/// A single [`I18n`] instance is loaded at application startup and accessed
/// globally via [`i18n()`]. Bundles are immutable after construction, so all
/// methods are cheap and lock-free.
pub struct I18n {
    bundles: HashMap<LanguageIdentifier, Arc<ConcurrentBundle>>,
    default_locale: LanguageIdentifier,
    supported: Vec<LanguageIdentifier>,
}

impl I18n {
    /// Load translations from `<root>/<locale>/*.ftl` for every supported locale.
    ///
    /// `supported` must include `default_locale`. At least the default locale
    /// must have at least one parseable `.ftl` file; missing translations for
    /// other locales emit a warning but do not fail.
    pub fn load_from_dir(
        root: impl AsRef<Path>,
        default_locale: LanguageIdentifier,
        supported: Vec<LanguageIdentifier>,
    ) -> Result<Self, I18nError> {
        let root = root.as_ref();
        if !root.is_dir() {
            return Err(I18nError::DirNotFound(root.to_path_buf()));
        }

        let mut bundles = HashMap::with_capacity(supported.len());
        for locale in &supported {
            let locale_dir = root.join(locale.to_string());
            if !locale_dir.is_dir() {
                if *locale == default_locale {
                    return Err(I18nError::MissingLocale(locale.clone()));
                }
                tracing::warn!(locale = %locale, "no i18n directory, falling back to default");
                continue;
            }

            let mut bundle: ConcurrentBundle = FluentBundle::new_concurrent(vec![locale.clone()]);
            bundle.set_use_isolating(false);

            let mut file_count = 0;
            for entry in fs::read_dir(&locale_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("ftl") {
                    continue;
                }
                let src = fs::read_to_string(&path)?;
                let resource =
                    FluentResource::try_new(src).map_err(|(_, errs)| I18nError::Parse {
                        path: path.clone(),
                        message: format!("{errs:?}"),
                    })?;
                bundle
                    .add_resource(resource)
                    .map_err(|errs| I18nError::Parse {
                        path: path.clone(),
                        message: format!("{errs:?}"),
                    })?;
                file_count += 1;
            }

            if file_count == 0 && *locale == default_locale {
                return Err(I18nError::MissingLocale(locale.clone()));
            }

            bundles.insert(locale.clone(), Arc::new(bundle));
        }

        if !bundles.contains_key(&default_locale) {
            return Err(I18nError::MissingLocale(default_locale));
        }

        Ok(Self {
            bundles,
            default_locale,
            supported,
        })
    }

    pub fn default_locale(&self) -> &LanguageIdentifier {
        &self.default_locale
    }

    pub fn supported(&self) -> &[LanguageIdentifier] {
        &self.supported
    }

    /// Return true if translations are loaded for the given locale.
    pub fn has_locale(&self, locale: &LanguageIdentifier) -> bool {
        self.bundles.contains_key(locale)
    }

    /// Format a message by key. Falls back to the default locale if the
    /// requested locale is missing the key, and finally to the key itself
    /// if no translation exists anywhere.
    pub fn format(
        &self,
        locale: &LanguageIdentifier,
        key: &str,
        args: Option<&FluentArgs>,
    ) -> String {
        if let Some(bundle) = self.bundles.get(locale) {
            if let Some(s) = try_format(bundle, key, args) {
                return s;
            }
        }

        if locale != &self.default_locale {
            if let Some(bundle) = self.bundles.get(&self.default_locale) {
                if let Some(s) = try_format(bundle, key, args) {
                    return s;
                }
            }
        }

        tracing::warn!(locale = %locale, %key, "missing translation, returning key literal");
        key.to_string()
    }
}

fn try_format(bundle: &ConcurrentBundle, key: &str, args: Option<&FluentArgs>) -> Option<String> {
    let msg = bundle.get_message(key)?;
    let pattern = msg.value()?;
    let mut errors = Vec::new();
    let out = bundle.format_pattern(pattern, args, &mut errors);
    if !errors.is_empty() {
        tracing::warn!(%key, ?errors, "fluent formatting errors");
    }
    Some(out.into_owned())
}

static GLOBAL_I18N: OnceLock<I18n> = OnceLock::new();

/// Install the globally accessible [`I18n`] instance. Idempotent — subsequent
/// calls after the first successful install are ignored.
pub fn init_i18n(i18n: I18n) {
    let _ = GLOBAL_I18N.set(i18n);
}

/// Access the globally installed [`I18n`]. Panics if [`init_i18n`] has not
/// been called — intended for use inside request handling where the app has
/// already initialized during startup.
pub fn i18n() -> &'static I18n {
    GLOBAL_I18N
        .get()
        .expect("i18n not initialized; call init_i18n() during startup")
}

/// Non-panicking accessor. Useful in tests or before startup completes.
pub fn try_i18n() -> Option<&'static I18n> {
    GLOBAL_I18N.get()
}
