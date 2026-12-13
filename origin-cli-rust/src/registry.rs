use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use reqwest::{Url, blocking::Client};

use crate::{
    accepted, api, client,
    contract::{EntryKind, Model, ModelSummary, RegistryPage, Revision, valid_id},
    downloads, registry_url,
};

/// Read an Origin registry and install verified revisions in a local library.
pub struct Registry {
    base: Url,
    client: Client,
}

impl Registry {
    pub fn new(base: Url) -> Result<Self> {
        Ok(Self {
            base: registry_url(base.as_str())?,
            client: client()?,
        })
    }

    pub fn catalog(
        &self,
        kind: EntryKind,
        page: u64,
        limit: Option<u32>,
        query: Option<&str>,
    ) -> Result<RegistryPage<ModelSummary>> {
        let mut endpoint = api(&self.base, &["api", "catalog", kind.collection()]);
        {
            let mut params = endpoint.query_pairs_mut();
            params.append_pair("page", &page.to_string());
            if let Some(limit) = limit {
                params.append_pair("limit", &limit.to_string());
            }
            if let Some(query) = query {
                params.append_pair("q", query);
            }
        }
        let response = self
            .client
            .get(endpoint)
            .timeout(Duration::from_secs(30))
            .send()
            .context("could not reach the registry")?;
        accepted(response)?.json().context("invalid index response")
    }

    pub fn entry(&self, kind: EntryKind, id: &str) -> Result<Model> {
        ensure!(valid_id(id), "invalid registry entry ID");
        let response = self
            .client
            .get(api(&self.base, &["api", kind.collection(), id]))
            .timeout(Duration::from_secs(30))
            .send()
            .context("could not reach the registry")?;
        let entry: Model = accepted(response)?
            .json()
            .context("invalid registry entry response")?;
        ensure!(
            entry.id == id && entry.kind == kind,
            "registry returned a different entry"
        );
        Ok(entry)
    }

    pub fn install(
        &self,
        home: &Path,
        kind: EntryKind,
        id: &str,
        revision: &Revision,
    ) -> Result<PathBuf> {
        downloads::install(&self.client, home, kind, id, revision)
    }
}
