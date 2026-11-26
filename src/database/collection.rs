use std::{fs, path::{Path, PathBuf}, time::UNIX_EPOCH};

use anyhow::Context;
use rusqlite::{Connection, fallible_streaming_iterator, params};

use crate::database::{entry::{Entry, EntryType}, fsys, queries, schema};
use std::time::SystemTime;



/// Reference to directory that holds all entries in a collection dir
pub struct Collection {
    pub path: PathBuf,
    pub description: String,
    pub entries: Vec<Entry>,
    pub last_viewed: SystemTime,

    db_path: PathBuf,
    db: Connection,
}

impl Collection {
    pub fn open(
        path: &Path,
    ) -> anyhow::Result<Self> {
        let path = path.canonicalize()?;
        let mosaic_dir = path.join(".mosaic");
        std::fs::create_dir_all(&mosaic_dir)?;

        let db_path = mosaic_dir.join("mosaic.db");
        let db = Connection::open(&db_path)?;

        let mut collection = Self {
            path, 
            description: String::new(),
            entries: Vec::new(),
            last_viewed: SystemTime::now(),
            db_path: db_path.clone(), 
            db,
        };
        
        if !db_path.exists() { collection.initialize()?; }
        collection.fill_db_with_entries()?;

        return Ok(collection);
    }

    fn fill_db_with_entries(&mut self) -> anyhow::Result<()> {
        for entry in fs::read_dir(&self.path)
            .context("Failed to read directory")?
        {
            let entry = entry.context("Failed to read directory entry")?;
            let file_name = entry.file_name();
            let file_name_str = file_name.to_string_lossy();

            if file_name_str.starts_with('.') {
                continue;
            }

            let kind = if entry.file_type()?.is_dir() {
                EntryType::ALBUM
            } else {
                EntryType::from_extension(
                    Path::new(&file_name)
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .unwrap_or("")
                )
            };

            if kind == EntryType::NONE {
                continue;
            }

            let file_size = fsys::get_entry_size(&entry.path())
                .context(format!("Failed to get size of {}", file_name_str))?;

            let metadata = fs::metadata(entry.path())?;
            let date_added = metadata
                .created()
                .unwrap_or(UNIX_EPOCH)
                .duration_since(UNIX_EPOCH)?
                .as_secs() as i64;

            // ignores any that are already there
            self.db.execute(
                queries::INSERT_ENTRY,
                params![
                    file_name_str.as_ref(),
                    kind.to_string(),
                    file_size as i64,
                    date_added,
                ]
            )
            .context(format!("Failed to insert {}", file_name_str))?;
        }

        return Ok(());
    }

    fn initialize(&mut self) -> rusqlite::Result<()> {
        dbg!("initializing new db");

        self.db.execute_batch(schema::FOREIGN_KEYS)?;
        self.db.execute_batch(schema::CREATE_ENTRIES)?;
        self.db.execute_batch(schema::CREATE_TAGS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_TAGS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_VIEW_STATS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_VIEW_HISTORY)?;

        return Ok(());
    }
}
