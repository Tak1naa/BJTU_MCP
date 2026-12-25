CREATE TABLE IF NOT EXISTS assistant_item(
seq INTEGER PRIMARY KEY,
 account INTEGER NOT NULL REFERENCES account(id) ON DELETE CASCADE,
 kind TEXT NOT NULL, id TEXT NOT NULL, body TEXT NOT NULL CHECK(json_valid(body)),
 updated INTEGER NOT NULL, UNIQUE(account,kind,id));
CREATE VIRTUAL TABLE IF NOT EXISTS assistant_fts USING fts5(text, tokenize='trigram');
CREATE TRIGGER IF NOT EXISTS assistant_insert AFTER INSERT ON assistant_item
 WHEN new.kind IN ('memory','program') BEGIN
 INSERT INTO assistant_fts(rowid,text) VALUES(new.rowid,new.body); END;
CREATE TRIGGER IF NOT EXISTS assistant_delete AFTER DELETE ON assistant_item
 WHEN old.kind IN ('memory','program') BEGIN
 DELETE FROM assistant_fts WHERE rowid=old.rowid; END;
CREATE TRIGGER IF NOT EXISTS assistant_update AFTER UPDATE ON assistant_item
 WHEN new.kind IN ('memory','program') BEGIN
 DELETE FROM assistant_fts WHERE rowid=old.rowid;
 INSERT INTO assistant_fts(rowid,text) VALUES(new.rowid,new.body); END;
