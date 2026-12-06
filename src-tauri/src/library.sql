CREATE TABLE IF NOT EXISTS formulas (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 latex TEXT NOT NULL CHECK(length(latex) BETWEEN 1 AND 100000),
 title TEXT NOT NULL DEFAULT '', category TEXT NOT NULL DEFAULT '', tags TEXT NOT NULL DEFAULT '',
 search_text TEXT NOT NULL,
 source TEXT NOT NULL CHECK(source IN ('manual','recognition')),
 saved INTEGER NOT NULL CHECK(saved IN (0,1)),
 favorite INTEGER NOT NULL DEFAULT 0 CHECK(favorite IN (0,1)),
 deleted INTEGER NOT NULL DEFAULT 0 CHECK(deleted IN (0,1)),
 created INTEGER NOT NULL, updated INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS formulas_recent ON formulas(deleted, updated DESC, id DESC);
CREATE TABLE IF NOT EXISTS draft (id INTEGER PRIMARY KEY CHECK(id=1), data TEXT NOT NULL);
PRAGMA user_version=1;
