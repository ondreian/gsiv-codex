-- A third way to perform a step: `repeat`.
--
-- Send `command` until the game says `expect`, for at most `timeout_ms`. Then
-- send nothing more and wait to arrive in `to_uid`.
--
-- The fog between the Cavern of Ages and the Rift needs it. One `north` does
-- not cross it, waiting does not either, and once the game says you are torn
-- to pieces the only thing left to do is wait. `cycle` is not that: it reads
-- an offer out of each reply and stops when the offers come round again, and
-- the fog says the same line every time.
--
-- Without words to stop on, or with no limit, it would send for ever, so the
-- table refuses both.
--
-- SQLite cannot alter a CHECK, so the table is rebuilt; 003 describes the
-- columns. `connector_step_matches` points here, and dropping the table would
-- cascade into it, so its rows are kept aside and put back.
CREATE TABLE connector_steps_new (
    connector_id TEXT    NOT NULL,
    kind         TEXT    NOT NULL,
    to_uid       INTEGER NOT NULL,
    seq          INTEGER NOT NULL,
    command      TEXT    NOT NULL,
    expect       TEXT    NOT NULL DEFAULT '',
    timeout_ms   INTEGER NOT NULL DEFAULT 0,
    action       TEXT    NOT NULL DEFAULT 'send'
                 CHECK (action IN ('send', 'cycle', 'repeat')),
    capture      TEXT    NOT NULL DEFAULT '',
    attempts     INTEGER NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    CHECK ((action = 'cycle') = (capture <> '')),
    CHECK ((action = 'cycle') = (attempts > 0)),
    CHECK (action <> 'repeat' OR (expect <> '' AND timeout_ms > 0)),
    PRIMARY KEY (connector_id, kind, to_uid, seq),
    FOREIGN KEY (connector_id, kind, to_uid)
        REFERENCES connector_destinations(connector_id, kind, to_uid) ON DELETE CASCADE
) WITHOUT ROWID;

INSERT INTO connector_steps_new
  (connector_id, kind, to_uid, seq, command, expect, timeout_ms, action, capture, attempts)
SELECT connector_id, kind, to_uid, seq, command, expect, timeout_ms, action, capture, attempts
  FROM connector_steps;
CREATE TEMP TABLE step_matches_kept AS SELECT * FROM connector_step_matches;

DROP TABLE connector_steps;
ALTER TABLE connector_steps_new RENAME TO connector_steps;
INSERT OR IGNORE INTO connector_step_matches SELECT * FROM step_matches_kept;
DROP TABLE step_matches_kept;
