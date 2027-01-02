use std::{fs, path::{Path, PathBuf}};

use anyhow::Context;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use toml::from_str;

/// saving loaded collections for next app startup
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CollectionMetadata {
    pub path: PathBuf,
    pub description: String,
    pub last_viewed: Timestamp,
}

#[derive(Debug, Serialize, Deserialize)]
struct CollectionList {
    #[serde(default)]
    pub items: Vec<CollectionMetadata>,
}

impl CollectionMetadata {
    pub fn load(path: &Path) -> anyhow::Result<Vec<CollectionMetadata>> {
        let buffer = fs::read_to_string(path)
            .with_context(|| {
                format!("Couldn't read collection registry at {}", path.display())
            })?;

        let list: CollectionList = from_str(&buffer)
            .with_context(|| {
                format!("Couldn't deserialize collection registry at {}", path.display())
            })?;

        return Ok(list.items);
    }

    pub fn update(
        path: &Path,
        collection: CollectionMetadata,
    ) -> anyhow::Result<()> {
        let mut items = if path.exists() {
            Self::load(path)?
        } else {
            Vec::new()
        };

        if let Some(existing) = items
            .iter_mut()
            .find(|item| item.path == collection.path
        ) {
            *existing = collection;
        } else {
            items.push(collection);
        }

        let list = CollectionList { items };

        let buffer = toml::to_string_pretty(&list)?;

        fs::write(path, buffer)
            .with_context(|| {
                format!("Couldn't update collection registry at {}", path.display())
            })?;

        return Ok(());
    }
}
