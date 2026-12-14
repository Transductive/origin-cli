use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::Args;
use reqwest::{
    Url,
    blocking::{Client, ClientBuilder},
};

mod command;
pub mod contract;
pub mod downloads;
pub mod registry;
mod upgrade;

pub use command::run;

const PUBLIC_ENDPOINT: &str = include_str!("../public-endpoint.txt");
const PUBLIC_LOCAL: &str = "http://localhost:8080";

#[derive(Args)]
pub struct Connection {
    /// Registry base URL. Overrides the endpoint environment variable.
    #[arg(long, global = true, conflicts_with = "local")]
    endpoint: Option<String>,

    /// Use the local stack even when an endpoint is configured in the environment.
    #[arg(long, global = true)]
    local: bool,
}

impl Connection {
    pub fn public_url(&self) -> Result<Url> {
        self.resolve(
            std::env::var("ORIGIN_ENDPOINT").ok().as_deref(),
            PUBLIC_ENDPOINT.trim(),
            PUBLIC_LOCAL,
        )
    }

    pub fn resolve(&self, configured: Option<&str>, default: &str, local: &str) -> Result<Url> {
        let endpoint = if self.local {
            local
        } else {
            self.endpoint.as_deref().or(configured).unwrap_or(default)
        };
        registry_url(endpoint)
    }
}

fn registry_url(value: &str) -> Result<Url> {
    let base = http_url(value)?;
    if base.query().is_some() || base.fragment().is_some() {
        bail!("the registry endpoint must be a base URL without a query or fragment")
    }
    Ok(base)
}

pub fn http_url(value: &str) -> Result<Url> {
    let url = Url::parse(value).context("expected an absolute HTTP or HTTPS URL")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        bail!("expected an HTTP or HTTPS URL without embedded credentials")
    }
    Ok(url)
}

pub fn api(base: &Url, segments: &[&str]) -> Url {
    let mut result = base.clone();
    result
        .path_segments_mut()
        .expect("HTTP URL supports path segments")
        .pop_if_empty()
        .extend(segments);
    result
}

pub fn client() -> Result<Client> {
    Ok(client_builder().build()?)
}

fn client_builder() -> ClientBuilder {
    Client::builder()
        .user_agent(concat!("origin-cli/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(None)
}

pub fn accepted(response: reqwest::blocking::Response) -> Result<reqwest::blocking::Response> {
    use std::io::Read;

    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let mut message = String::new();
    let _ = response.take(2048).read_to_string(&mut message);
    bail!("registry returned HTTP {status}: {}", message.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_connection_prefers_flag_then_env_then_default_and_can_force_local() -> Result<()> {
        let default = PUBLIC_ENDPOINT.trim();
        let configured = Some("https://mirror.example/catalog");
        let mut connection = Connection {
            endpoint: None,
            local: false,
        };
        assert_eq!(
            connection.resolve(None, default, PUBLIC_LOCAL)?.origin(),
            http_url(default)?.origin()
        );
        assert_eq!(
            connection
                .resolve(configured, default, PUBLIC_LOCAL)?
                .path(),
            "/catalog"
        );
        connection.endpoint = Some("https://staging.example/origin".into());
        let base = connection.resolve(configured, default, PUBLIC_LOCAL)?;
        assert_eq!(
            api(&base, &["api", "catalog", "models"]).as_str(),
            "https://staging.example/origin/api/catalog/models"
        );
        connection.endpoint = None;
        connection.local = true;
        assert_eq!(
            connection.resolve(configured, default, PUBLIC_LOCAL)?,
            http_url(PUBLIC_LOCAL)?
        );
        Ok(())
    }
}
