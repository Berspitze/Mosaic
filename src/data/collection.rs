use std::{cell::RefCell, path::PathBuf, rc::Rc};

use crate::{config::collections::CollectionMetadata, data::{entry::entry_data::{EntryId, EntryInfo, EntryMetadata}, registry::Registry}};

pub struct Collection {
    /// load at startup
    metadata: CollectionMetadata,

    /// load at seletion
    pub registry: Registry,
}

impl Collection {
    pub fn open(metadata: CollectionMetadata) -> anyhow::Result<Self> {
        return Ok(Self {
            registry: Registry::new(&metadata.path)?,
            metadata,
        });
    }

    pub fn register(&mut self, _path: PathBuf) -> anyhow::Result<EntryId> {
        return Ok(EntryId(0));
    }

    pub fn remove(&mut self, _id: EntryId) -> anyhow::Result<()> {
        return Ok(());
    }

    pub fn get_metadata(&self, _id: EntryId) -> Option<Rc<RefCell<EntryMetadata>>> {
        return None;
    }

    pub fn get_info(&self, _id: EntryId) -> Option<Rc<RefCell<EntryInfo>>> {
        return None;
    }

    pub fn search(&self, _query: &str) -> Vec<EntryId> {
        return Vec::new();
    }

    // pub fn entries(&self) -> &Registry {
    //     return &self.registry;
    // }

    pub fn save(&mut self) -> anyhow::Result<()> {
        return Ok(());
    }
}
