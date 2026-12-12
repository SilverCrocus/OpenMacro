//! An AI key and sharing permission are local to one destination. Never
//! infer consent from the presence of a key or a restored settings row.
use dioxus::prelude::*;
use openmacro_ai::{ModelChoice, Provider};
use url::Url;

use super::{AiSettings, SETTINGS};
use crate::state::AppState;

#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
struct Service {
    provider: Provider,
    address: String,
}

impl Service {
    fn new(provider: Provider, address: &str) -> Option<Self> {
        if provider != Provider::Custom {
            return Some(Self {
                provider,
                address: String::new(),
            });
        }
        let address = address.trim();
        if address.contains(['\\', '\r', '\n', '\t']) {
            return None;
        }
        if !address.starts_with("https://") && !address.starts_with("http://") {
            return None;
        }
        let url = Url::parse(address).ok()?;
        let host = url.host_str()?;
        // Permission covers this exact base path. Never store URL credentials
        // or forward a bearer token through a redirect.
        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || !(url.scheme() == "https" || (url.scheme() == "http" && host == "127.0.0.1"))
        {
            return None;
        }
        Some(Self {
            provider,
            address: url.as_str().trim_end_matches('/').to_string(),
        })
    }
}

impl AiSettings {
    fn service(&self) -> Option<Service> {
        Service::new(self.provider, &self.base_url)
    }

    pub fn destination(&self) -> Option<String> {
        let service = self.service()?;
        Some(if service.provider == Provider::Custom {
            service.address
        } else {
            service.provider.label().to_string()
        })
    }
}

/// Stored in the device's private, backup-excluded folder. A pre-migration
/// key is limited to the last saved service and requires fresh approval.
#[derive(Clone, Default, PartialEq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub(crate) struct Access {
    service: Option<Service>,
    key: Option<String>,
    allowed: bool,
}

impl Access {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn legacy(key: String, saved: Option<&AiSettings>) -> Self {
        Self {
            service: saved.and_then(AiSettings::service),
            key: Some(key),
            allowed: false,
        }
    }

    fn same_service(&self, settings: &AiSettings) -> bool {
        self.service.is_some() && self.service == settings.service()
    }

    fn ready(&self, settings: &AiSettings) -> bool {
        self.allowed
            && self.same_service(settings)
            && !settings.model.trim().is_empty()
            && (settings.provider == Provider::Custom || self.key.is_some())
    }

    fn permits(&self, settings: &AiSettings, choice: &ModelChoice) -> bool {
        self.ready(settings)
            && self.service
                == Service::new(
                    choice.provider,
                    choice.base_url.as_deref().unwrap_or_default(),
                )
            && !choice.model.is_empty()
            && (choice.model == settings.model.trim()
                || choice.model == settings.second_model.trim())
    }

    fn can_reuse(&self, settings: &AiSettings) -> bool {
        self.key.is_some() && self.same_service(settings)
    }

    fn approve(&self, settings: &AiSettings, entered: &str) -> Result<Self, String> {
        let service = settings
            .service()
            .ok_or("Check the address before allowing AI logging.")?;
        let key = match entered.trim() {
            "" if self.can_reuse(settings) => self.key.clone(),
            "" => None,
            value => Some(value.to_string()),
        };
        let next = Self {
            service: Some(service),
            key,
            allowed: true,
        };
        if !next.ready(settings) {
            return Err("Choose a model and enter a key if the service requires one.".into());
        }
        Ok(next)
    }
}

static ACCESS: GlobalSignal<Access> = Signal::global(Access::default);

pub fn ready() -> bool {
    ACCESS.read().ready(&SETTINGS.read())
}

pub(super) fn load(state: AppState) {
    *ACCESS.write() = state.persist.peek().load_ai_access();
}

pub fn has_key() -> bool {
    ACCESS.read().key.is_some()
}

pub fn key_hint(settings: &AiSettings) -> Option<String> {
    let access = ACCESS.read();
    let key = access.key.as_ref()?;
    if !access.can_reuse(settings) {
        return None;
    }
    let ending: String = key
        .chars()
        .skip(key.chars().count().saturating_sub(4))
        .collect();
    let label = if key.chars().count() > 8 {
        format!("Key ending in {ending}")
    } else {
        "Saved key".into()
    };
    if !access.allowed {
        Some(format!(
            "{label}. Confirm this key belongs to the selected service before allowing access."
        ))
    } else {
        Some(label)
    }
}

pub fn allow(state: AppState, entered: &str) -> Result<(), String> {
    let next = ACCESS.peek().approve(&SETTINGS.peek(), entered)?;
    apply(state, next)
}

pub fn disconnect(state: AppState, forget_key: bool) -> Result<(), String> {
    let mut access = ACCESS.peek().clone();
    if forget_key {
        access = Access::default();
    } else if !access.allowed {
        return Ok(());
    } else {
        access.allowed = false;
    }
    apply(state, access)
}

fn apply(state: AppState, access: Access) -> Result<(), String> {
    if let Err(error) = state.persist.peek().save_ai_access(&access) {
        if !access.allowed {
            ACCESS.write().allowed = false;
            crate::second_opinion::clear(state);
            return Err(format!(
                "{error} AI is off for this session. Try again before restarting."
            ));
        }
        return Err(error);
    }
    *ACCESS.write() = access;
    crate::second_opinion::clear(state);
    Ok(())
}

pub(super) fn for_request(choice: &ModelChoice) -> Result<String, String> {
    let access = ACCESS.peek();
    if !access.permits(&SETTINGS.peek(), choice) {
        return Err("Check your service and allow AI logging in More → AI logging.".into());
    }
    Ok(access.key.clone().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(settings: &AiSettings) -> ModelChoice {
        ModelChoice::new(settings.provider, &settings.model, Some(&settings.base_url))
    }

    #[test]
    fn saved_key_and_restored_settings_alone_cannot_authorise_ai() {
        let settings = AiSettings::default();
        let old = Access::legacy("test-only".into(), Some(&settings));
        let unknown = Access::legacy("test-only".into(), None);
        assert!(unknown.approve(&settings, "").is_err());
        assert!(!old.ready(&settings));
        let approved = old.approve(&settings, "").unwrap();
        assert!(approved.permits(&settings, &choice(&settings)));
        let other = AiSettings {
            provider: Provider::OpenAi,
            ..settings.clone()
        };
        assert!(old.approve(&other, "").is_err());
        assert!(!approved.ready(&other));
        assert!(!approved.permits(&settings, &choice(&other)));
        assert!(approved.approve(&other, "").is_err());
        assert!(
            !Access {
                allowed: false,
                ..approved
            }
            .ready(&settings)
        );
    }

    #[test]
    fn custom_authorization_covers_one_base_address_and_current_models_only() {
        let mut settings = AiSettings {
            provider: Provider::Custom,
            model: "local".into(),
            base_url: "https://example.org/v1/".into(),
            ..AiSettings::default()
        };
        let access = Access::default().approve(&settings, "test-only").unwrap();
        let original = choice(&settings);
        assert!(access.permits(&settings, &original));
        settings.base_url = "https://example.org/v2".into();
        assert!(!access.permits(&settings, &original));
        assert!(!access.ready(&settings));
        let other = access.approve(&settings, "").unwrap();
        assert!(other.key.is_none());
        assert!(!other.permits(&settings, &original));
        let queued = choice(&settings);
        settings.model = "changed".into();
        assert!(!other.permits(&settings, &queued));
        settings.second_model = "local".into();
        assert!(other.permits(&settings, &queued));
    }

    #[test]
    fn custom_urls_require_https_or_loopback_without_embedded_secrets() {
        for address in ["http://127.0.0.1:8080/v1", "https://example.org/v1"] {
            assert!(Service::new(Provider::Custom, address).is_some());
        }
        for address in [
            "http://example.org",
            "https://a:b@example.org",
            "https://example.org/?key=value",
            "https://example.org#private",
            "http-bad",
            "ftp://example.org",
            "http://127.0.0.1.example.org",
        ] {
            assert!(Service::new(Provider::Custom, address).is_none());
        }
    }
}
