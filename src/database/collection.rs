use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::database::{entry::{Entry, EntryType}, schema, queries};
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
    pub fn new(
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
            db_path, 
            db,
        };
        
        collection.initialize()?;

        return Ok(collection);
    }

    pub fn open(path: &Path) -> anyhow::Result<Self> {
        return Ok(Self {
            path: todo!(),
            description: todo!(),
            entries: todo!(),
            last_viewed: todo!(),
            db_path: todo!(),
            db: todo!(),
        });
    }

    fn get_files(dir: &Path) -> Vec<PathBuf> {
        return std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                matches!(
                    p.extension().and_then(|e| e.to_str()),
                    Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "mp4")
                )
            })
            .collect();
    }

    pub fn initialize(&mut self) -> rusqlite::Result<()> {
        self.db.execute_batch(schema::FOREIGN_KEYS)?;
        self.db.execute_batch(schema::CREATE_ENTRIES)?;
        self.db.execute_batch(schema::CREATE_TAGS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_TAGS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_VIEW_STATS)?;
        self.db.execute_batch(schema::CREATE_ENTRY_VIEW_HISTORY)?;

        return Ok(());
    }
}
