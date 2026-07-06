use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Deserialize};

#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub package: PackageMetadata,

    #[serde(default)]
    pub language: LanguageConfig,

    #[serde(default)]
    pub source: SourceConfig,

    #[serde(default)]
    pub dependencies: HashMap<String, Dependency>,
}


#[derive(Debug, Deserialize)]
pub struct PackageMetadata {
    pub name: String,
    pub version: String,
}


#[derive(Debug, Deserialize, Default)]
pub struct LanguageConfig {
    pub version: Option<String>,
}


#[derive(Debug, Deserialize, Default)]
pub struct SourceConfig {
    #[serde(default = "default_source_root")]
    pub root: PathBuf,
}


#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Dependency {
    Path {
        path: PathBuf,
    },

    // Version {
    //     version: String,
    // }, Omitted due to lack of registry like crates.io

    Git {
        git: String,
        version: Option<String>,
    },
}


fn default_source_root() -> PathBuf {
    PathBuf::from("src")
}