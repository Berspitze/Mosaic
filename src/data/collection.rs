use std::{cell::RefCell, path::{Path, PathBuf}, rc::Rc};
use jiff::Timestamp;

use crate::data::{entry::entry_data::{EntryId, EntryInfo, EntryMetadata}, registry::Registry};

pub struct Collection {
    pub path: PathBuf,
    pub description: String,
    pub last_viewed: Timestamp,
    pub registry: Registry,
}

impl Collection {
    pub fn open(path: &Path) -> anyhow::Result<Self> {


        return Ok(Self {
            path: path.to_path_buf(),
            description: "None".into(),
            last_viewed: Timestamp::now(),
            registry: Registry::new(path)?,
        });
    }

    pub fn register(&mut self, path: PathBuf) -> anyhow::Result<EntryId> {
        return Ok(EntryId(0));
    }

    pub fn remove(&mut self, id: EntryId) -> anyhow::Result<()> {
        return Ok(());
    }

    pub fn get_metadata(&self, id: EntryId) -> Option<Rc<RefCell<EntryMetadata>>> {
        return None;
    }

    pub fn get_info(&self, id: EntryId) -> Option<Rc<RefCell<EntryInfo>>> {
        return None;
    }

    pub fn search(&self, query: &str) -> Vec<EntryId> {
        return Vec::new();
    }

    pub fn entries(&self) -> &Registry {
        return &self.registry;
    }

    pub fn save(&mut self) -> anyhow::Result<()> {
        return Ok(());
    }
}
