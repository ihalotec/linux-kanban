-- Draft schema v0.1. Reference, not an applied migration.
PRAGMA foreign_keys=ON;
CREATE TABLE projects(id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE TABLE lanes(id TEXT PRIMARY KEY NOT NULL, project_id TEXT NOT NULL REFERENCES projects(id), label TEXT NOT NULL, position INTEGER NOT NULL, UNIQUE(project_id,id));
CREATE TABLE cards(id TEXT PRIMARY KEY NOT NULL, project_id TEXT NOT NULL REFERENCES projects(id), lane_id TEXT NOT NULL, title TEXT NOT NULL CHECK(length(trim(title))>0), body TEXT NOT NULL DEFAULT '', position INTEGER NOT NULL, archived_at INTEGER, updated_at INTEGER NOT NULL, FOREIGN KEY(project_id,lane_id) REFERENCES lanes(project_id,id));
CREATE INDEX cards_board ON cards(project_id,lane_id,archived_at,position,id);
CREATE TABLE card_events(id INTEGER PRIMARY KEY, card_id TEXT NOT NULL REFERENCES cards(id), actor TEXT NOT NULL, action TEXT NOT NULL, details_json TEXT NOT NULL CHECK(json_valid(details_json)), occurred_at INTEGER NOT NULL);
CREATE INDEX card_events_timeline ON card_events(card_id,id);
CREATE TABLE view_preferences(project_id TEXT PRIMARY KEY NOT NULL REFERENCES projects(id), value_json TEXT NOT NULL CHECK(json_valid(value_json)));
CREATE TABLE github_items(id TEXT PRIMARY KEY NOT NULL, repository_id INTEGER NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('issue','pull_request')), number INTEGER NOT NULL, url TEXT NOT NULL, UNIQUE(repository_id,kind,number));
CREATE TABLE card_github_links(card_id TEXT NOT NULL REFERENCES cards(id), github_item_id TEXT NOT NULL REFERENCES github_items(id), PRIMARY KEY(card_id,github_item_id));
CREATE TABLE check_snapshots(github_item_id TEXT NOT NULL REFERENCES github_items(id), workflow_id INTEGER NOT NULL, run_id INTEGER NOT NULL, attempt INTEGER NOT NULL, head_sha TEXT NOT NULL, status TEXT NOT NULL, conclusion TEXT, observed_at INTEGER NOT NULL, url TEXT NOT NULL, PRIMARY KEY(github_item_id,run_id,attempt));
