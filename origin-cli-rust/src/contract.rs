//! Read API types and safe local artifact paths.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    LanguageModels,
    ClassicalMl,
    Tensors,
    Vision,
    Multimodal,
    #[default]
    Other,
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LanguageModels => "Language models",
            Self::ClassicalMl => "Classical ML",
            Self::Tensors => "Tensors",
            Self::Vision => "Vision",
            Self::Multimodal => "Multimodal",
            Self::Other => "Other",
        })
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SourceProvider {
    HuggingFace,
    Ollama,
    Git,
    Local,
    Other,
}

impl fmt::Display for SourceProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HuggingFace => "Hugging Face",
            Self::Ollama => "Ollama",
            Self::Git => "Git",
            Self::Local => "Local",
            Self::Other => "Other",
        })
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SourceMethod {
    Pulled,
    Built,
}

impl fmt::Display for SourceMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pulled => "Pulled",
            Self::Built => "Built",
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub provider: SourceProvider,
    pub method: SourceMethod,
    pub location: String,
    pub at: String,
    #[serde(rename = "ref", skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(untagged, deny_unknown_fields)]
pub enum DerivationInput {
    Internal {
        model: String,
        revision: String,
    },
    External {
        url: String,
        #[serde(rename = "ref")]
        reference: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Derivation {
    pub inputs: Vec<DerivationInput>,
    pub change: String,
    pub at: String,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    #[default]
    Model,
    Dataset,
}

impl EntryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Dataset => "dataset",
        }
    }

    pub fn collection(self) -> &'static str {
        match self {
            Self::Model => "models",
            Self::Dataset => "datasets",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Task {
    Chat,
    Tensor,
    LinearRegression,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum DatasetRole {
    Training,
    Evaluation,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DatasetReference {
    pub role: DatasetRole,
    pub dataset: String,
    pub revision: String,
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Usage {
    pub runtime: String,
    pub example: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tag {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Artifact {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    pub path: String,
    pub format: String,
    pub quantization: String,
    pub bytes: u64,
    pub sha256: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Revision {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<Task>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub datasets: Vec<DatasetReference>,
    pub files: Vec<Artifact>,
    #[serde(default)]
    pub provenance: Vec<Provenance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub derivation: Option<Derivation>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    #[serde(default)]
    pub kind: EntryKind,
    pub name: String,
    #[serde(default)]
    pub category: Category,
    pub publisher: String,
    pub mark: String,
    pub color: String,
    pub description: String,
    pub documentation: String,
    pub source: Option<String>,
    pub license: String,
    pub downloads: u64,
    #[serde(default)]
    pub views: u64,
    pub usage: Usage,
    pub revisions: Vec<Revision>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModelSummary {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    pub id: String,
    #[serde(default)]
    pub kind: EntryKind,
    pub name: String,
    #[serde(default)]
    pub category: Category,
    pub publisher: String,
    pub mark: String,
    pub color: String,
    pub description: String,
    pub license: String,
    pub downloads: u64,
    #[serde(default)]
    pub views: u64,
    pub featured: Artifact,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegistryPage<T> {
    pub entries: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub limit: u32,
}

fn portable_component(part: &str) -> bool {
    let stem = part
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || stem
            .strip_prefix("COM")
            .or_else(|| stem.strip_prefix("LPT"))
            .is_some_and(|tail| {
                matches!(tail, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")
            });
    !part.is_empty()
        && part.len() <= 255
        && !part.ends_with('.')
        && !reserved
        && part
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}

pub fn valid_id(value: &str) -> bool {
    value.len() <= 128
        && portable_component(value)
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && !value.bytes().any(|c| c.is_ascii_uppercase())
}

pub fn valid_path(path: &str) -> bool {
    path.len() <= 768 && path.split('/').all(portable_component)
}
