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
        let endpoint = api(&self.base, &["api", kind.collection(), id, "downloads"]);
        let mut reporting_available = true;
        downloads::install_with_observer(&self.client, home, kind, id, revision, |path| {
            if !reporting_available {
                return;
            }
            // Reporting is best effort. Artifact delivery and verification remain independent.
            let result = self
                .client
                .post(endpoint.clone())
                .query(&[("revision", revision.id.as_str()), ("path", path)])
                .timeout(Duration::from_secs(2))
                .send()
                .and_then(reqwest::blocking::Response::error_for_status);
            if result.is_err() {
                eprintln!("Download accounting unavailable; continuing with the transfer.");
                reporting_available = false;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
        time::Instant,
    };

    #[test]
    fn download_reports_each_new_artifact_and_continues_if_accounting_is_unavailable() -> Result<()>
    {
        for status in ["202 Accepted", "503 Service Unavailable"] {
            let listener = TcpListener::bind("127.0.0.1:0")?;
            listener.set_nonblocking(true)?;
            let base = Url::parse(&format!("http://{}", listener.local_addr()?))?;
            let server = thread::spawn(move || -> Result<Vec<String>> {
                let mut requests = Vec::new();
                let deadline = Instant::now() + Duration::from_secs(10);
                while requests.len() < 2 {
                    let (mut socket, _) = match listener.accept() {
                        Ok(connection) => connection,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            ensure!(
                                Instant::now() < deadline,
                                "timed out waiting for HTTP requests"
                            );
                            thread::sleep(Duration::from_millis(10));
                            continue;
                        }
                        Err(error) => return Err(error.into()),
                    };
                    socket.set_read_timeout(Some(Duration::from_secs(5)))?;
                    let mut request = String::new();
                    let mut reader = BufReader::new(&mut socket);
                    loop {
                        let mut line = String::new();
                        reader.read_line(&mut line)?;
                        if line == "\r\n" || line.is_empty() {
                            break;
                        }
                        request.push_str(&line);
                    }
                    let (response, body) = if request.starts_with("POST ") {
                        (status, "")
                    } else {
                        ("200 OK", "abc")
                    };
                    write!(
                        socket,
                        "HTTP/1.1 {response}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )?;
                    requests.push(request);
                }
                Ok(requests)
            });
            let revision: Revision = serde_json::from_value(serde_json::json!({
                "id": "v1",
                "files": [{
                    "path": "artifact.bin",
                    "format": "Binary",
                    "quantization": "",
                    "bytes": 3,
                    "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
                    "url": base.join("artifact.bin")?.as_str()
                }]
            }))?;
            let registry = Registry::new(base)?;
            let home = tempfile::tempdir()?;
            let path = registry.install(home.path(), EntryKind::Model, "example", &revision)?;
            assert_eq!(std::fs::read(path.join("artifact.bin"))?, b"abc");
            let requests = server.join().expect("test server panicked")?;
            assert!(
                requests[0].starts_with(
                    "POST /api/models/example/downloads?revision=v1&path=artifact.bin "
                )
            );
            assert!(
                requests[0]
                    .to_ascii_lowercase()
                    .contains("user-agent: origin-cli/")
            );
            assert!(requests[1].starts_with("GET /artifact.bin "));
            assert_eq!(
                registry.install(home.path(), EntryKind::Model, "example", &revision)?,
                path
            );
        }
        Ok(())
    }
}
