use std::{collections::HashMap, path::{Path, PathBuf}};

use rusqlite::Connection;

use crate::data::{entry::{entry_data::{EntryId, EntryInfo, EntryMetadata}, entry_resources::EntryResources}, tag::TagCache};

use super::database::Database;

pub struct Registry {
    path: PathBuf,
    db: Database,

    // file metadata
    metadata: HashMap<EntryId, EntryMetadata>,

    // user defined data
    details: HashMap<EntryId, EntryInfo>,

    // runtime rendering resources
    render_resources: HashMap<EntryId, EntryResources>,

    tag_cache: TagCache,
}

impl Registry {
    pub fn new(path: &Path) -> anyhow::Result<Self> {
        let path = path.canonicalize()?;
        let mosaic_dir = path.join(".mosaic");
        std::fs::create_dir_all(&mosaic_dir)?;

        let db_path = mosaic_dir.join("mosaic.db");
        let conn = Connection::open(&db_path)?;

        
        let mut collection = Self {
            path: path.to_path_buf(),
            db: Database::open(conn)?,
            metadata: HashMap::new(),
            details: HashMap::new(),
            render_resources: HashMap::new(),
            tag_cache: TagCache::new(Vec::new()),
        };

        collection.scan_root();

        return Ok(collection);
    }

    pub fn register_entry() {}

    /// checks db vs. all files in dir for additions
    fn scan_root(&mut self) -> anyhow::Result<()> {


        return Ok(());
    }
}

