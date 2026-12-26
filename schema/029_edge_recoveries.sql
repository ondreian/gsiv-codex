-- World, slice 29: how a way is opened once it has refused you.
--
-- `failure_remedies` (009) says what to do about a failure wherever it
-- happens: a closed way is opened with `open`. Some ways have a routine of
-- their own instead. The stone door under the crown of Aenatumgana answers
-- `open door` with "There doesn't seem to be any way to do that." and opens
-- to a ring turned until a stone meets its word, a hundred mana, a touch and
-- a name.
--
-- So a recovery hangs on one edge and answers one failure class. A client
-- runs it only after the game has refused the move that way, in place of that
-- class's remedies, and then sends the move again.
--
-- **It is not a prelude** (008). A prelude runs on every pass, and here a
-- needless pass does harm: turning the ring takes the crown's charge away.
--
-- Every step says what the game answers when it worked, because the next one
-- is wasted or worse without it. A step whose answer never comes ends the
-- recovery, and the way is unavailable to this character for now.
--
-- No key to `edges` or `failure_classes`, for the reason `edge_preludes`
-- gives: an overlay's edge does not exist until overlays are applied. The
-- publishable suite checks both.
CREATE TABLE edge_recovery_steps (
    from_uid INTEGER NOT NULL,
    to_uid   INTEGER NOT NULL,
    command  TEXT    NOT NULL,
    -- The failure it answers: `way-is-closed`.
    class_id TEXT    NOT NULL,
    seq      INTEGER NOT NULL,
    -- How to perform the step. `send` and `cycle` are `connector_steps`'
    -- words (003).
    --
    --   send   send `send` once.
    --   cycle  send `send` until the answer is `expect`, at most `attempts`
    --          times.
    --   mana   spend `mana` at `target`, with any spells. Which ones is a
    --          fact about the character, so it is the client's to choose. A
    --          client that cannot supply it should find out before step one.
    action   TEXT    NOT NULL CHECK (action IN ('send', 'cycle', 'mana')),
    send     TEXT    NOT NULL DEFAULT '',
    -- `mana` only: the thing to cast at, as the game's commands name it.
    target   TEXT    NOT NULL DEFAULT '',
    mana     INTEGER NOT NULL DEFAULT 0 CHECK (mana >= 0),
    -- A regex for the answer that means it worked, anchored to the start of
    -- its line: a character's own words, and anybody else's, come back as a
    -- line too, and a quoted answer is not an answer.
    expect   TEXT    NOT NULL CHECK (expect LIKE '^%'),
    -- `cycle` only: a regex for the answer that means send it again. Any
    -- other answer, or none, ends the step: sending again before the last one
    -- was answered could turn the ring past the place it had to stop.
    again    TEXT    NOT NULL DEFAULT '' CHECK (again = '' OR again LIKE '^%'),
    attempts INTEGER NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    CHECK ((action = 'cycle') = (again <> '')),
    CHECK ((action = 'cycle') = (attempts > 0)),
    CHECK ((action = 'mana') = (mana > 0)),
    CHECK ((action = 'mana') = (target <> '')),
    CHECK ((action = 'mana') = (send = '')),
    PRIMARY KEY (from_uid, to_uid, command, class_id, seq)
) WITHOUT ROWID;
