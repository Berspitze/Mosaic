use std::path::PathBuf;

use jiff::{Timestamp, ToSpan, ZonedDateTime, civil::Date};

use crate::data::tag::{TagCache, TagId};
use super::entry_type::EntryType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryId(pub i64);

#[derive(Clone)]
pub struct EntryMetadata {
    pub path: PathBuf,
    pub file_type: EntryType,
    pub size: u64,
    pub modified: Timestamp,
    pub created: Option<Timestamp>,
}

impl EntryMetadata {
    pub fn get_file_name(&self) -> Option<&str> {
        self.path.file_stem()?.to_str()
    }

    pub fn get_created(&self) -> Option<String> {
        self.created.map(|date| date.to_string())
    }

    pub fn get_modified(&self) -> String {
        self.modified.to_string()
    }

    pub fn get_file_type(&self) -> String {
        self.file_type.to_string()
    }

    pub fn get_type_name(&self) -> String {
        self.file_type.to_type_string()
    }
}

impl Default for EntryMetadata {
    fn default() -> Self {
        Self {
            path: PathBuf::new(),
            file_type: EntryType::default(),
            size: 0,
            modified: Timestamp::now(),
            created: None,
        }
    }
}

#[derive(Clone, Default)]
pub struct EntryInfo {
    pub description: Option<String>,
    pub creator: Option<String>,
    pub source: Option<String>,
    pub tags: Vec<TagId>,
    pub total_views: u32,
    pub view_history: Vec<Date>,
}

impl EntryInfo {
    pub fn get_description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn get_creator(&self) -> Option<&str> {
        self.creator.as_deref()
    }

    pub fn get_source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    pub fn get_tags_as_vec_string(&self, cache: &TagCache) -> Vec<String> {
        self.tags
            .iter()
            .filter_map(|&id| cache.get(id))
            .collect()
    }

    pub fn get_n_views(&self, n: i32) -> u32 {
        let today = ZonedDateTime::now().date();
        let cutoff = today - n.days();

        self.view_history
            .iter()
            .filter(|&&date| date >= cutoff && date <= today)
            .count() as u32
    }
}
