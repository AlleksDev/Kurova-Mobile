BEGIN IMMEDIATE;
CREATE TABLE options(id INTEGER PRIMARY KEY CHECK(id=1),data TEXT NOT NULL);
INSERT INTO options VALUES(1,'{}');
CREATE TABLE sync_state(id INTEGER PRIMARY KEY CHECK(id=1),owner TEXT NOT NULL,cursor TEXT);
CREATE TABLE outbox(id TEXT PRIMARY KEY REFERENCES sessions(id));
CREATE TRIGGER queue_finished AFTER UPDATE OF record ON sessions
WHEN json_extract(new.record,'$.finished') IS NOT NULL AND EXISTS(SELECT 1 FROM sync_state)
BEGIN INSERT OR IGNORE INTO outbox VALUES(new.id); END;
PRAGMA user_version=2;
COMMIT;
