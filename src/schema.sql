CREATE TABLE IF NOT EXISTS events (
  id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  date TEXT NOT NULL,
  program TEXT NOT NULL,
  questions TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS invites (
  token TEXT PRIMARY KEY NOT NULL,
  event_id INTEGER NOT NULL REFERENCES events(id),
  guest TEXT NOT NULL,
  availability TEXT CHECK(availability IN ('Ja', 'Nei', 'Usikker')),
  food TEXT NOT NULL DEFAULT '',
  answers TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX IF NOT EXISTS invites_by_event ON invites(event_id);
CREATE TABLE IF NOT EXISTS portraits (
  token TEXT NOT NULL PRIMARY KEY REFERENCES invites(token) ON DELETE CASCADE,
  id TEXT NOT NULL UNIQUE,
  jpeg BLOB NOT NULL
);
