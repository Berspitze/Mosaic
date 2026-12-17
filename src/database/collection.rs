use std::{collections::HashMap, fs, path::{Path, PathBuf}, time::UNIX_EPOCH};

use anyhow::Context;
use chrono::NaiveDate;
use rusqlite::{Connection, fallible_streaming_iterator, params};

use crate::database::{entry::{Entry, EntryType}, fsys, queries::{self, INC_DAILY_VIEWS, INC_TOTAL_VIEWS}, schema};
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

        let collection = Self {
            path, 
            description: String::new(),
            entries: Vec::new(),
            last_viewed: SystemTime::now(),
            db_path: db_path.clone(), 
            db,
        };
        
        return Ok(collection);
    }

    pub fn initialize(&mut self) -> anyhow::Result<()> {
        if !self.db_path.exists() { self.init_db()?; }
        self.register_entries()?;
        self.load_entries()?;

        return Ok(());
    }

    pub fn inc_entry_views(&mut self, entry_id: i64) -> anyhow::Result<()> {
        let tx = self.db.transaction()?;
        tx.execute(queries::INC_TOTAL_VIEWS, [entry_id])?;
        tx.execute(queries::INC_DAILY_VIEWS, [entry_id])?;
        tx.commit()?;

        return Ok(());
    }

    pub fn add_tag(&mut self, tag: String) -> anyhow::Result<()> {
        self.db.execute(queries::INSERT_TAG, [tag])?;
        return Ok(());
    }

    pub fn add_tag_to_entry(&mut self, entry_id: i64, tag: &str) -> anyhow::Result<()> {
        let tx = self.db.transaction()?;
        tx.execute(queries::INSERT_TAG, [tag])?;
        tx.execute(queries::ADD_TAG_TO_ENTRY, params![entry_id, tag])?;
        tx.commit()?;

        return Ok(());
    }


    fn register_entries(&mut self) -> anyhow::Result<()> {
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

    fn init_db(&mut self) -> rusqlite::Result<()> {
        dbg!("initializing new db");

        self.db.execute_batch(schema::FOREIGN_KEYS)?;
        self.db.execute_batch(schema::CREATE_ENTRIES)?;
        self.db.execute_batch(schema::CREATE_TAGS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_TAGS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_VIEW_STATS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_VIEW_HISTORY)?;

        return Ok(());
    }

    fn load_entries(&mut self) -> anyhow::Result<()> {
        // 1. Entries + view counts
        let mut entries: Vec<Entry> = {
            let mut stmt = self.db.prepare(queries::SELECT_ALL_ENTRIES)?;
            let rows = stmt.query_map([], |row| {
                Ok(Entry {
                    id: row.get(0)?,
                    path: PathBuf::from(row.get::<_, String>(1)?),
                    entry_type: EntryType::from_string(&row.get::<_, String>(2)?),
                    metadata: super::entry::EntryMetadata::Image { width: 10, height: 10 }, // row.get(3)?,
                    date_added: queries::get_date(row, 4)?,
                    creator: String::new(),
                    source: String::new(),
                    description: row.get(5)?,
                    total_views: row.get(6)?,
                    views_today: row.get(7)?,
                    tags: Vec::new(),
                    view_history: Vec::new(),
                    texture_handle: None,
                })
            })?;
            rows.collect::<Result<_, _>>()?
        };

        // Map entry id -> position in the Vec
        let index: HashMap<i64, usize> = entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.id, i))
            .collect();

        // 2. Tags
        {
            let mut stmt = self.db.prepare(queries::SELECT_ALL_ENTRY_TAGS)?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let entry_id: i64 = row.get(0)?;
                if let Some(&i) = index.get(&entry_id) {
                    entries[i].tags.push(row.get(1)?);
                }
            }
        }

        // 3. View history
        {
            let mut stmt = self.db.prepare(queries::SELECT_ALL_VIEW_HISTORY)?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let entry_id: i64 = row.get(0)?;
                if let Some(&i) = index.get(&entry_id) {
                    entries[i]
                        .view_history
                        .push((queries::get_date(row, 1)?, row.get(2)?));
                }
            }
        }

        self.entries = entries;
        return Ok(());
    }

    fn update_entries(&mut self) -> anyhow::Result<()> {

        return Ok(());
    }

    fn unregister_entries(&mut self) -> anyhow::Result<()> {
        return Ok(());
    }
}
