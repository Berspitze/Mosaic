/*
===============================================================================
 DATABASE QUERY REFERENCE
===============================================================================

ENTRY QUERIES
-------------------------------------------------------------------------------

INSERT_ENTRY
    Purpose: Insert a new media entry. Does nothing if path already exists.
    Requires: path, type, file_size
    Returns:  Number of affected rows (0 if already exists).

UPSERT_ENTRY
    Purpose: Insert an entry or refresh scraper-owned metadata if it exists.
    Requires: path, type, file_size
    Returns:  Number of affected rows.
    Note:    Preserves creator, description, and source.

UPDATE_ENTRY
    Purpose: Update user-provided entry metadata.
    Requires: creator, description, source, entry_id
    Returns:  Number of affected rows.

DELETE_ENTRY
    Purpose: Delete an entry and its associated tags and statistics.
    Requires: entry_id
    Returns:  Number of affected rows.

GET_ENTRY
    Purpose: Retrieve a single entry by its database ID.
    Requires: entry_id
    Returns:  Entry columns or no rows.

GET_ENTRY_BY_PATH
    Purpose: Retrieve a single entry using its unique file path.
    Requires: path
    Returns:  Entry columns or no rows.

GET_ALL_ENTRIES
    Purpose: Retrieve all entries, newest additions first.
    Requires: None
    Returns:  All entry columns.

GET_ENTRY_ID_BY_PATH
    Purpose: Retrieve the database ID associated with a file path.
    Requires: path
    Returns:  Entry ID or no rows.


TAG QUERIES
-------------------------------------------------------------------------------

INSERT_TAG
    Purpose: Create a tag if it doesn't already exist.
    Requires: tag_name
    Returns:  Number of affected rows.

GET_TAG_ID
    Purpose: Retrieve the database ID of a tag.
    Requires: tag_name
    Returns:  Tag ID or no rows.

GET_ENTRY_TAGS
    Purpose: Retrieve all tag names associated with an entry.
    Requires: entry_id
    Returns:  List of tag names.

INSERT_ENTRY_TAG
    Purpose: Associate an existing tag with an entry.
    Requires: entry_id, tag_id
    Returns:  Number of affected rows.
    Note:    Does nothing if the relationship already exists.

DELETE_ENTRY_TAG
    Purpose: Remove a specific tag association from an entry.
    Requires: entry_id, tag_id
    Returns:  Number of affected rows.

DELETE_ALL_ENTRY_TAGS
    Purpose: Remove every tag association from an entry.
    Requires: entry_id
    Returns:  Number of affected rows.


VIEWING STATISTICS
-------------------------------------------------------------------------------

RECORD_VIEW
    Purpose: Increment an entry's lifetime view count.
    Requires: entry_id
    Returns:  Number of affected rows.
    Note:    Creates the statistics record if it doesn't exist.

RECORD_DAILY_VIEW
    Purpose: Increment an entry's view count for a particular day.
    Requires: entry_id, view_date (YYYY-MM-DD)
    Returns:  Number of affected rows.
    Note:    Creates a daily record if it doesn't exist.

GET_TOTAL_VIEWS
    Purpose: Retrieve the lifetime view count of an entry.
    Requires: entry_id
    Returns:  Total view count (0 if no statistics exist).

GET_TODAYS_VIEWS
    Purpose: Retrieve the view count for a specific day.
    Requires: entry_id, view_date (YYYY-MM-DD)
    Returns:  Daily view count (0 if no views exist).

GET_VIEW_HISTORY
    Purpose: Retrieve an entry's daily view history.
    Requires: entry_id, start_date, end_date (YYYY-MM-DD)
    Returns:  List of (view_date, view_count), oldest first.
    Note:    Use a 365-day date range.

PRUNE_VIEW_HISTORY
    Purpose: Delete daily view records older than a specified date.
    Requires: cutoff_date (YYYY-MM-DD)
    Returns:  Number of deleted rows.
    Note:    Does not affect lifetime view counts.


COMBINED ENTRY QUERIES
-------------------------------------------------------------------------------

GET_ENTRIES_WITH_STATS
    Purpose: Retrieve all entries with lifetime and today's view counts.
    Requires: today (YYYY-MM-DD)
    Returns:  Entry metadata + total_views + views_today.
    Note:    Does not load tags or full viewing history.

SEARCH_ENTRIES
    Purpose: Search entries by path, creator, or description.
    Requires: search_pattern (e.g. "%keyword%")
    Returns:  Matching entry metadata.

FILTER_ENTRIES_BY_TAG
    Purpose: Retrieve all entries associated with a particular tag.
    Requires: tag_name
    Returns:  Matching entry metadata.


===============================================================================
*/

use chrono::NaiveDate;
use rusqlite::Row;

pub fn get_date(row: &Row, idx: usize) -> rusqlite::Result<NaiveDate> {
    let s: String = row.get(idx)?;
    NaiveDate::parse_from_str(&s, "%Y-%m-%d").map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e))
    })
}

// for startup
pub const INSERT_ENTRY: &str = "
INSERT INTO entries (
    path,
    type,
    file_size,
    date_added
)
VALUES (?1, ?2, ?3, ?4)
ON CONFLICT(path) DO NOTHING;
";

pub const SELECT_ALL_ENTRIES: &str = "
SELECT e.id, e.path, e.type, e.file_size, date(e.date_added, 'unixepoch', 'localtime'), e.description,
       COALESCE(s.total_views, 0),
       COALESCE(h.view_count, 0)
FROM entries e
LEFT JOIN entry_view_stats s
       ON s.entry_id = e.id
LEFT JOIN entry_view_history h
       ON h.entry_id = e.id AND h.view_date = date('now', 'localtime')
ORDER BY e.date_added DESC
";

pub const SELECT_ALL_ENTRY_TAGS: &str = "
SELECT et.entry_id, t.name
FROM entry_tags et
JOIN tags t ON t.id = et.tag_id
ORDER BY t.name
";

pub const SELECT_ALL_VIEW_HISTORY: &str = "
SELECT entry_id, view_date, view_count
FROM entry_view_history
ORDER BY view_date
";



// tags
// ?1 = entry_id
pub const GET_ENTRY_TAGS: &str = "
SELECT t.name FROM tags t
JOIN entry_tags et ON et.tag_id = t.id
WHERE et.entry_id = ?1
ORDER BY t.name
";

// ?1 = old name, 
// ?2 = new name
pub const UPDATE_TAG: &str = "
UPDATE tags SET name = ?2 WHERE name = ?1
";

// ?1 = name
pub const INSERT_TAG: &str = "
INSERT INTO tags (name) VALUES (?1)
ON CONFLICT (name) DO NOTHING
";

// ?1 = entry_id
// ?2 = name
pub const ADD_TAG_TO_ENTRY: &str = "
INSERT OR IGNORE INTO entry_tags (entry_id, tag_id)
SELECT ?1, id FROM tags WHERE name = ?2
";

// ?1 = entry_id
// ?2 = name
pub const REMOVE_TAG_FROM_ENTRY: &str = "
DELETE FROM entry_tags
WHERE entry_id = ?1
  AND tag_id = (SELECT id FROM tags WHERE name = ?2)
";

// cleanup tags
pub const DELETE_UNUSED_TAGS: &str = "
DELETE FROM tags
WHERE id NOT IN (SELECT tag_id FROM entry_tags)
";


// handle views
// ?1 = entry_id
pub const INC_TOTAL_VIEWS: &str = "
INSERT INTO entry_view_stats (entry_id, total_views) VALUES (?1, 1)
ON CONFLICT (entry_id) DO UPDATE SET total_views = total_views + 1
";

// ?1 = entry_id
pub const INC_DAILY_VIEWS: &str = "
INSERT INTO entry_view_history (entry_id, view_date, view_count)
VALUES (?1, date('now', 'localtime'), 1)
ON CONFLICT (entry_id, view_date) DO UPDATE SET view_count = view_count + 1
";


// // db queries for data
// pub const INSERT_ENTRY: &str = "
// INSERT INTO entries (
//     path,
//     type,
//     file_size,
//     date_added
// )
// VALUES (?1, ?2, ?3, ?4)
// ON CONFLICT(path) DO NOTHING;
// ";
//
// pub const UPSERT_ENTRY: &str = "
// INSERT INTO entries (
//     path,
//     type,
//     file_size
// )
// VALUES (?1, ?2, ?3)
// ON CONFLICT(path) DO UPDATE SET
//     type      = excluded.type,
//     file_size = excluded.file_size;
// ";
//
// pub const UPDATE_ENTRY: &str = "
// UPDATE entries
// SET
//     creator     = ?1,
//     description = ?2,
//     source      = ?3
// WHERE id = ?4;
// ";
//
// pub const DELETE_ENTRY: &str = "
// DELETE FROM entries
// WHERE id = ?1;
// ";
//
// pub const GET_ENTRY: &str = "
// SELECT *
// FROM entries
// WHERE id = ?1;
// ";
//
// pub const GET_ENTRY_BY_PATH: &str = "
// SELECT *
// FROM entries
// WHERE path = ?1;
// ";
//
// pub const GET_ALL_ENTRIES: &str = "
// SELECT *
// FROM entries
// ORDER BY date_added DESC;
// ";
//
// pub const GET_ENTRY_ID_BY_PATH: &str = "
// SELECT id
// FROM entries
// WHERE path = ?1;
// ";
//
//
// //
// // Tag queries
// //
//
// pub const INSERT_TAG: &str = "
// INSERT INTO tags (name)
// VALUES (?1)
// ON CONFLICT(name) DO NOTHING;
// ";
//
// pub const GET_TAG_ID: &str = "
// SELECT id
// FROM tags
// WHERE name = ?1;
// ";
//
// pub const GET_ENTRY_TAGS: &str = "
// SELECT t.name
// FROM tags t
// JOIN entry_tags et ON et.tag_id = t.id
// WHERE et.entry_id = ?1
// ORDER BY t.name COLLATE NOCASE;
// ";
//
// pub const INSERT_ENTRY_TAG: &str = "
// INSERT INTO entry_tags (entry_id, tag_id)
// VALUES (?1, ?2)
// ON CONFLICT(entry_id, tag_id) DO NOTHING;
// ";
//
// pub const DELETE_ENTRY_TAG: &str = "
// DELETE FROM entry_tags
// WHERE entry_id = ?1
// AND tag_id = ?2;
// ";
//
// pub const DELETE_ALL_ENTRY_TAGS: &str = "
// DELETE FROM entry_tags
// WHERE entry_id = ?1;
// ";
//
//
// //
// // Viewing statistics
// //
//
// // Increment lifetime views.
// // Creates the statistics record if it doesn't exist.
//
// pub const RECORD_VIEW: &str = "
// INSERT INTO entry_view_stats (
//     entry_id,
//     total_views
// )
// VALUES (?1, 1)
// ON CONFLICT(entry_id) DO UPDATE SET
//     total_views = total_views + 1;
// ";
//
// // Increment today's views.
// // Creates a new daily record if it doesn't exist.
//
// pub const RECORD_DAILY_VIEW: &str = "
// INSERT INTO entry_view_history (
//     entry_id,
//     view_date,
//     view_count
// )
// VALUES (?1, ?2, 1)
// ON CONFLICT(entry_id, view_date) DO UPDATE SET
//     view_count = view_count + 1;
// ";
//
// // Get lifetime views.
//
// pub const GET_TOTAL_VIEWS: &str = "
// SELECT COALESCE((
//     SELECT total_views
//     FROM entry_view_stats
//     WHERE entry_id = ?1
// ), 0);
// ";
//
// // Get today's views.
//
// pub const GET_TODAYS_VIEWS: &str = "
// SELECT COALESCE((
//     SELECT view_count
//     FROM entry_view_history
//     WHERE entry_id = ?1
//     AND view_date = ?2
// ), 0);
// ";
//
// // Get the last 365 days of viewing history.
//
// pub const GET_VIEW_HISTORY: &str = "
// SELECT view_date, view_count
// FROM entry_view_history
// WHERE entry_id = ?1
// AND view_date >= ?2
// AND view_date <= ?3
// ORDER BY view_date ASC;
// ";
//
// // Delete history older than 365 days.
//
// pub const PRUNE_VIEW_HISTORY: &str = "
// DELETE FROM entry_view_history
// WHERE view_date < ?1;
// ";
//
//
// //
// // Combined entry queries
// //
//
// // Retrieve entries with their lifetime and today's views.
// // Does not load the full viewing history.
//
// pub const GET_ENTRIES_WITH_STATS: &str = "
// SELECT
//     e.id,
//     e.path,
//     e.type,
//     e.file_size,
//     e.date_added,
//     e.creator,
//     e.description,
//     e.source,
//
//     COALESCE(s.total_views, 0) AS total_views,
//     COALESCE(h.view_count, 0) AS views_today
//
// FROM entries e
//
// LEFT JOIN entry_view_stats s
//     ON s.entry_id = e.id
//
// LEFT JOIN entry_view_history h
//     ON h.entry_id = e.id
//     AND h.view_date = ?1
//
// ORDER BY e.date_added DESC;
// ";
//
//
// // Search entries by path, creator, or description.
//
// pub const SEARCH_ENTRIES: &str = "
// SELECT id, path, type, file_size, date_added,
//        creator, description, source
// FROM entries
// WHERE
//     path LIKE ?1
//     OR creator LIKE ?1
//     OR description LIKE ?1
// ORDER BY date_added DESC;
// ";
//
//
// // Filter entries by tag.
//
// pub const FILTER_ENTRIES_BY_TAG: &str = "
// SELECT e.*
// FROM entries e
// JOIN entry_tags et ON et.entry_id = e.id
// JOIN tags t ON t.id = et.tag_id
// WHERE t.name = ?1
// ORDER BY e.date_added DESC;
// ";

