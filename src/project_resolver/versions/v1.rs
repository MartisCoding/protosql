mod manifest;

use manifest::Manifest;

use std::{
    collections::HashMap,
    path::PathBuf,
};


#[derive(Debug, thiserror::Error)]
pub enum ProtoSqlV1ProjectResolverError {
    #[error("Filesystem error during filesystem interaction: {0}")]
    FsError(#[from] std::io::Error),

    #[error("Failed to parse manifest: {0}")]
    ManifestParseError(#[from] toml::de::Error),

    #[error("Invalid project manifest: {0}")]
    InvalidManifest(String),

    #[error("Manifest protosql.toml not found in: {0}")]
    ManifestNotFound(PathBuf)
}


pub struct ProtoSqlV1ProjectResolver {
    root: PathBuf,
}

pub struct Project {
    pub root: PathBuf,
    pub name: String,
    pub packages: HashMap<String, Package>,
    pub source_dirs: Vec<PathBuf>,
}

pub struct Package {
    pub name: String,
    pub version: String,
    pub root: PathBuf,
}


impl ProtoSqlV1ProjectResolver {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn load_manifest(&self) -> Result<Manifest, ProtoSqlV1ProjectResolverError> {
        let manifest_path = self.root.join("protosql.toml");

        let content = std::fs::read_to_string(manifest_path);

        let manifest = toml::from_str(&content)?;

        Ok(manifest)
    } 

    fn resolve_packages(&self, manifest: &Manifest) -> Result<HashMap<String, Package>, ProtoSqlV1ProjectResolverError> {
        let mut packages = HashMap::new();

        for (name, path) in &manifest.dependencies {
            
        }
    }
}