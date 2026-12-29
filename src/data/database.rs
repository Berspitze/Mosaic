use rusqlite::Connection;
use std::path::Path;

use crate::data::sqlite::{queries, schema};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(conn: Connection) -> anyhow::Result<Self> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;

        let db = Self { conn };
        db.initialize()?;
        return Ok(db);
    }

    // pub fn insert_entry(
    //     &self,
    //     path: &str,
    //     entry_type: EntryType,
    //     file_size: u64,
    //     data_added: i64,
    // ) -> Result<EntryId> {
    //     self.conn.execute(
    //         queries::INSERT_ENTRY,
    //         params![path, entry_type.as_str(), file_size as i64, date_added],
    //     )?;
    //
    //     let id: i64 = self.conn.query_row(
    //         queries::SELECT_ENTRY_ID_BY_PATH,
    //         [path],
    //         |row| row.get(0),
    //     )?;
    //     return Ok(EntryId(id));
    // }
    
    fn initialize(&self) -> anyhow::Result<()> {
        self.conn.execute_batch(schema::CREATE_ENTRIES)?;
        self.conn.execute_batch(schema::CREATE_TAGS)?;
        self.conn.execute_batch(schema::CREATE_ENTRY_TAGS)?;
        self.conn.execute_batch(schema::CREATE_ENTRY_VIEW_STATS)?;
        self.conn.execute_batch(schema::CREATE_ENTRY_VIEW_HISTORY)?;

        return Ok(());
    }

}
