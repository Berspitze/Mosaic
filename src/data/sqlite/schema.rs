// db structure
pub const FOREIGN_KEYS: &str = "
PRAGMA foreign_keys = ON;
";

pub const CREATE_ENTRIES: &str = "
CREATE TABLE IF NOT EXISTS entries (
    id          INTEGER PRIMARY KEY,
    path        TEXT    NOT NULL UNIQUE,
    type        TEXT    NOT NULL
        CHECK (type IN ('video', 'image', 'album')),
    file_size   INTEGER NOT NULL,
    date_added  INTEGER NOT NULL DEFAULT (unixepoch()),
    creator     TEXT,
    description TEXT,
    source      TEXT
);

CREATE INDEX IF NOT EXISTS idx_entries_creator
    ON entries(creator);

CREATE INDEX IF NOT EXISTS idx_entries_date_added
    ON entries(date_added);
";

pub const CREATE_TAGS: &str = "
CREATE TABLE IF NOT EXISTS tags (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);
";

pub const CREATE_ENTRY_TAGS: &str = "
CREATE TABLE IF NOT EXISTS entry_tags (
    entry_id INTEGER NOT NULL,
    tag_id   INTEGER NOT NULL,

    PRIMARY KEY (entry_id, tag_id),

    FOREIGN KEY (entry_id)
        REFERENCES entries(id)
        ON DELETE CASCADE,

    FOREIGN KEY (tag_id)
        REFERENCES tags(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_entry_tags_tag_id
    ON entry_tags(tag_id);
";

// viewing statistics
pub const CREATE_ENTRY_VIEW_STATS: &str = "
CREATE TABLE IF NOT EXISTS entry_view_stats (
    entry_id    INTEGER PRIMARY KEY,
    total_views INTEGER NOT NULL DEFAULT 0,
        CHECK (total_views >= 0)

    FOREIGN KEY (entry_id)
        REFERENCES entries(id)
        ON DELETE CASCADE
);
";

pub const CREATE_ENTRY_VIEW_HISTORY: &str = "
CREATE TABLE IF NOT EXISTS entry_view_history (
    entry_id   INTEGER NOT NULL,
    view_date  TEXT    NOT NULL,
    view_count INTEGER NOT NULL DEFAULT 0
        CHECK (view_count >= 0),

    PRIMARY KEY (entry_id, view_date),

    FOREIGN KEY (entry_id)
        REFERENCES entries(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_view_history_date
    ON entry_view_history(view_date);
";
