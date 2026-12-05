-- Starter migration for the local board, not yet wired into the Rust core.
CREATE TABLE projects (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0)
);
CREATE TABLE lanes (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id),
    label TEXT NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    UNIQUE (project_id, id),
    UNIQUE (project_id, position)
);
CREATE TABLE cards (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id),
    lane_id INTEGER NOT NULL,
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    FOREIGN KEY (project_id, lane_id) REFERENCES lanes(project_id, id)
);
CREATE INDEX cards_board ON cards(project_id, lane_id, position, id);
CREATE TABLE card_events (
    id INTEGER PRIMARY KEY,
    card_id INTEGER NOT NULL REFERENCES cards(id),
    kind TEXT NOT NULL,
    details_json TEXT NOT NULL CHECK (json_valid(details_json)),
    occurred_at_ms INTEGER NOT NULL
);
CREATE INDEX card_events_timeline ON card_events(card_id, id);
