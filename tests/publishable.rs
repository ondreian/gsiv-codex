//! Whether a built codex is fit to publish.
//!
//! These run against the artifact rather than against the schema. A constraint
//! says a row *cannot* be written; these say a database can be written entirely
//! within its constraints and still be wrong — a gate hung on nothing, a
//! mechanism whose commands cannot be sent, a road to a room the file has never
//! heard of.
//!
//! Every one of them is here because it happened. None is hypothetical.
//!
//! Run against whatever `CODEX` names, defaulting to the built artifact. In CI
//! that is the one the job just built; locally it is the one you are working
//! on.

use rusqlite::Connection;

/// The codex under test, or `None` when there is not one to test.
fn codex() -> Option<Connection> {
    // `CODEX` first, so CI tests the artifact the job just built. Otherwise
    // the installed one, which is what a person working on this has.
    let path = match std::env::var("CODEX") {
        Ok(p) => std::path::PathBuf::from(p),
        Err(_) => std::path::PathBuf::from(std::env::var("HOME").ok()?)
            .join(".local/share/urnon/codex.db3"),
    };
    if !path.exists() {
        eprintln!("no codex at {}; skipping", path.display());
        return None;
    }
    // Read-only. Locally this is the codex a person is running, and opening
    // it through `schema::open` migrated it: a test run once upgraded an
    // installed 0.12.0 to schema 27 under a live daemon, leaving its stamp
    // saying 26 (2026-09-28). A test reads; it never writes.
    Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()
}

fn rows(conn: &Connection, sql: &str) -> Vec<String> {
    let Ok(mut stmt) = conn.prepare(sql) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let Ok(mut q) = stmt.query([]) else {
        return out;
    };
    while let Ok(Some(row)) = q.next() {
        out.push(row.get::<_, String>(0).unwrap_or_default());
    }
    out
}

/// A condition nobody references forbids nothing.
///
/// The Voln gate shipped this way: `voln-seeking` was defined, carried its
/// terms and its `forbid`, and was hung on no connector at all — so eight
/// Symbol of Seeking connectors offered a Voln-rank-26 road to anybody who
/// asked. It looked complete from every angle except this one.
#[test]
fn every_condition_is_hung_on_something() {
    let Some(conn) = codex() else { return };
    let orphans = rows(
        &conn,
        "SELECT c.id FROM conditions c
          WHERE NOT EXISTS (SELECT 1 FROM edge_conditions e WHERE e.condition_id = c.id)
            AND NOT EXISTS (SELECT 1 FROM connector_conditions k WHERE k.condition_id = c.id)
            AND NOT EXISTS (SELECT 1 FROM preludes p WHERE p.condition_id = c.id)
            AND NOT EXISTS (SELECT 1 FROM edge_costs w WHERE w.waived_by = c.id)
          ORDER BY c.id",
    );
    assert!(
        orphans.is_empty(),
        "conditions defined and referenced by nothing, so they forbid nothing: {orphans:?}"
    );
}

/// A mechanism with no commands cannot be executed by whoever is handed it.
#[test]
fn every_connector_destination_can_be_invoked() {
    let Some(conn) = codex() else { return };
    let silent = rows(
        &conn,
        "SELECT d.connector_id || ' -> ' || d.to_uid
           FROM connector_destinations d
          WHERE NOT EXISTS (
                  SELECT 1 FROM connector_steps s
                   WHERE s.connector_id = d.connector_id
                     AND s.kind = d.kind AND s.to_uid = d.to_uid)
          ORDER BY 1",
    );
    assert!(
        silent.is_empty(),
        "destinations with no steps, which a client cannot act on: {silent:?}"
    );
}

/// A `cycle` asks until the answer is the one it wants. Without the list of
/// answers it wants, it asks twenty times and gives up.
///
/// This is the shape Symbol of Seeking was published in before anything could
/// execute it, and the shape it briefly returned to when the accepted names
/// moved from the room to the step.
#[test]
fn every_cycling_step_knows_what_it_is_waiting_for() {
    let Some(conn) = codex() else { return };
    let deaf = rows(
        &conn,
        "SELECT s.connector_id || ' -> ' || s.to_uid || ' seq ' || s.seq
           FROM connector_steps s
          WHERE s.action = 'cycle'
            AND NOT EXISTS (
                  SELECT 1 FROM connector_step_matches m
                   WHERE m.connector_id = s.connector_id AND m.kind = s.kind
                     AND m.to_uid = s.to_uid AND m.seq = s.seq)
          ORDER BY 1",
    );
    assert!(
        deaf.is_empty(),
        "cycling steps with nothing to match against: {deaf:?}"
    );
}

/// A placeholder that names nothing cannot be filled.
///
/// `rub #{item}` and `go #{portal}` shipped for months. Both said a
/// substitution was wanted and neither said what to substitute, so the periapt
/// to the Sanctum was published and unexecutable the whole time.
#[test]
fn every_placeholder_names_its_target() {
    let Some(conn) = codex() else { return };
    let blind = rows(
        &conn,
        "SELECT connector_id || ': ' || command FROM connector_steps
          WHERE command LIKE '%#{item}%'
             OR command LIKE '%#{portal}%'
             OR command LIKE '%#{setting}%'
          ORDER BY 1",
    );
    assert!(
        blind.is_empty(),
        "placeholders with no target, which nothing can fill: {blind:?}"
    );
}

/// A road to a room the file has never heard of strands whoever takes it.
#[test]
fn every_road_leads_to_a_room_that_exists() {
    let Some(conn) = codex() else { return };
    let nowhere = rows(
        &conn,
        "SELECT d.connector_id || ' -> ' || d.to_uid
           FROM connector_destinations d
          WHERE d.kind = 'fixed'
            AND NOT EXISTS (SELECT 1 FROM rooms r WHERE r.uid = d.to_uid)
          UNION ALL
         SELECT 'circuit ' || c.id || ' -> ' || c.to_uid
           FROM circuits c
          WHERE NOT EXISTS (SELECT 1 FROM rooms r WHERE r.uid = c.to_uid)
          ORDER BY 1",
    );
    assert!(
        nowhere.is_empty(),
        "roads to rooms this codex does not describe: {nowhere:?}"
    );
}

/// A circuit is a ring you join and walk. Without entries there is no way on,
/// without moves there is no ring, and without an exit there is no way off.
#[test]
fn every_circuit_can_be_joined_walked_and_left() {
    let Some(conn) = codex() else { return };
    let broken = rows(
        &conn,
        "SELECT c.id || ': ' ||
                (SELECT count(*) FROM circuit_entries e WHERE e.circuit_id = c.id) || ' entries, ' ||
                (SELECT count(*) FROM circuit_moves m WHERE m.circuit_id = c.id) || ' moves, ' ||
                (SELECT count(*) FROM circuit_exits x WHERE x.circuit_id = c.id) || ' exits'
           FROM circuits c
          WHERE (SELECT count(*) FROM circuit_entries e WHERE e.circuit_id = c.id) = 0
             OR (SELECT count(*) FROM circuit_moves m WHERE m.circuit_id = c.id) = 0
             OR (SELECT count(*) FROM circuit_exits x WHERE x.circuit_id = c.id) = 0
          ORDER BY 1",
    );
    assert!(broken.is_empty(), "circuits missing a part: {broken:?}");
}

/// An entry index past the end of the ring sends a walker off the list.
#[test]
fn no_circuit_entry_points_past_its_ring() {
    let Some(conn) = codex() else { return };
    let past = rows(
        &conn,
        "SELECT e.circuit_id || ' room ' || e.room_uid || ' at ' || e.seq
           FROM circuit_entries e
          WHERE e.seq >= (SELECT count(*) FROM circuit_moves m WHERE m.circuit_id = e.circuit_id)
          ORDER BY 1",
    );
    assert!(past.is_empty(), "entries indexed past the ring: {past:?}");
}

/// A region marked transient that names no rooms changes nothing, and reads as
/// though it does — which is worse than not marking it.
#[test]
fn every_transient_region_covers_rooms() {
    let Some(conn) = codex() else { return };
    let empty = rows(
        &conn,
        "SELECT t.set_name FROM transient_exits t
          WHERE NOT EXISTS (
                  SELECT 1 FROM room_set_terms s
                    JOIN room_facets f ON f.type = s.key AND f.detail = s.value
                   WHERE s.set_name = t.set_name AND s.op = 'facet')
            AND NOT EXISTS (
                  SELECT 1 FROM room_set_terms s
                   WHERE s.set_name = t.set_name AND s.op = 'room')
          ORDER BY 1",
    );
    assert!(
        empty.is_empty(),
        "regions marked transient that cover no rooms: {empty:?}"
    );
}

/// A published artifact says what it is. Without this a downloaded file is a
/// filename and a hope.
#[test]
fn the_artifact_says_what_it_is() {
    let Some(conn) = codex() else { return };
    for key in ["version", "schema_version", "urnon_min", "built_at"] {
        let value: String = conn
            .query_row("SELECT value FROM codex_meta WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .unwrap_or_default();
        assert!(!value.is_empty(), "codex_meta is missing {key}");
    }

    // The schema version in the stamp must be the schema version of the file.
    // They drift when a migration lands and the stamp is written from a
    // constant somebody forgot to bump.
    let stamped: i64 = conn
        .query_row(
            "SELECT CAST(value AS INTEGER) FROM codex_meta WHERE key = 'schema_version'",
            [],
            |r| r.get(0),
        )
        .expect("a stamped schema version");
    let actual: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .expect("the file's own");
    assert_eq!(stamped, actual, "the stamp disagrees with the file");
}

/// Nothing vanishes without saying so.
///
/// Every wayto in the vendored mapdb must end up somewhere a reader can find:
/// published as an edge, recorded in the audit, recorded as an ambiguous
/// command, or pointing at a Lich room the game never names. There is no fifth
/// case, and until this test existed there were 5,158 of one — script edges
/// the extractor declined with a bare `continue`, leaving no trace of having
/// been looked at, plus 546 plain edges lost to building from urnon's store
/// instead of from the mapdb.
#[test]
fn every_wayto_is_published_or_accounted_for() {
    let Some(conn) = codex() else { return };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/map.json");
    let Ok(json) = std::fs::read_to_string(&path) else {
        eprintln!("no vendored mapdb at {}; skipping", path.display());
        return;
    };
    let Ok(rooms) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
        eprintln!("mapdb did not parse; skipping");
        return;
    };

    // The same projection the importer uses: a Lich room stands for its first
    // uid, and a room with no uid at all is a place the game does not name.
    let mut uid_of = std::collections::HashMap::new();
    for r in &rooms {
        if let (Some(id), Some(uid)) = (
            r.get("id").and_then(serde_json::Value::as_i64),
            r.get("uid")
                .and_then(serde_json::Value::as_array)
                .and_then(|a| a.first())
                .and_then(serde_json::Value::as_i64),
        ) {
            uid_of.insert(id, uid);
        }
    }

    let set = |sql: &str| -> std::collections::HashSet<(i64, String)> {
        let Ok(mut stmt) = conn.prepare(sql) else {
            return Default::default();
        };
        let mut out = std::collections::HashSet::new();
        if let Ok(mut q) = stmt.query([]) {
            while let Ok(Some(row)) = q.next() {
                if let (Ok(a), Ok(b)) = (row.get(0), row.get::<_, String>(1)) {
                    out.insert((a, b));
                }
            }
        }
        out
    };
    let published = set("SELECT from_uid, CAST(to_uid AS TEXT) FROM edges");
    let audited = set("SELECT from_uid, CAST(to_uid AS TEXT) FROM script_edge_disposition");
    let ambiguous = set("SELECT from_uid, command FROM ambiguous_commands");
    if published.is_empty() {
        eprintln!("codex has no edges; skipping");
        return;
    }

    let mut silent = Vec::new();
    for r in &rooms {
        let Some(id) = r.get("id").and_then(serde_json::Value::as_i64) else {
            continue;
        };
        let Some(wayto) = r.get("wayto").and_then(serde_json::Value::as_object) else {
            continue;
        };
        for (target, command) in wayto {
            let (Some(&from), Some(&to)) = (
                uid_of.get(&id),
                target.parse::<i64>().ok().and_then(|i| uid_of.get(&i)),
            ) else {
                continue; // an endpoint the game never names
            };
            let key = (from, to.to_string());
            if published.contains(&key) || audited.contains(&key) {
                continue;
            }
            let Some(command) = command.as_str() else {
                continue;
            };
            if ambiguous.contains(&(from, command.to_string())) {
                continue;
            }
            silent.push(format!(
                "{from} -> {to}: {}",
                command
                    .replace('\n', " ; ")
                    .chars()
                    .take(70)
                    .collect::<String>()
            ));
        }
    }
    silent.sort();
    assert!(
        silent.is_empty(),
        "{} wayto dropped with nothing published and nothing said: {:?}",
        silent.len(),
        &silent[..silent.len().min(8)]
    );
}

/// A hunt is priced with the creature's own numbers, so an artifact whose
/// harvest came back empty prices every creature as harmless and unhittable.
///
/// A floor rather than an exact count: lich-5 adds creatures and fills in
/// measurements, and neither should fail a release. At harvest (lich-5
/// 9b4ed1c9) 559 of 627 creatures had an AS and 534 a melee DS; a parser that
/// broke on one field would drop far below either.
#[test]
fn creatures_carry_the_numbers_a_hunt_is_priced_with() {
    let Some(conn) = codex() else { return };
    let count = |sql: &str| rows(&conn, sql).first().and_then(|n| n.parse::<i64>().ok());
    let attacking = count(
        "SELECT CAST(COUNT(DISTINCT creature) AS TEXT) FROM creature_attacks
          WHERE roll = 'as' AND lo IS NOT NULL",
    );
    let defending =
        count("SELECT CAST(COUNT(*) AS TEXT) FROM creature_defenses WHERE melee_lo IS NOT NULL");
    assert!(
        attacking >= Some(500),
        "creatures with a measured AS: {attacking:?}"
    );
    assert!(
        defending >= Some(500),
        "creatures with a measured melee DS: {defending:?}"
    );
}

/// A row above its creature's listed top is somebody else's blow. The one
/// exception has two swings, both read by eye.
#[test]
fn a_usual_swing_is_no_stronger_than_the_top_one() {
    let Some(conn) = codex() else { return };
    let over = rows(
        &conn,
        "SELECT s.creature FROM creature_swings s JOIN creature_attacks a USING (creature)
          WHERE a.roll = 'as' GROUP BY s.creature HAVING s.usual_as > 1.15 * max(a.hi)",
    );
    assert_eq!(over, ["fulminating stormborn primordial"]);
    let knight = rows(
        &conn,
        "SELECT CAST(usual_as AS TEXT) FROM creature_swings
          WHERE creature = 'infernal death knight'",
    );
    assert_eq!(knight.len(), 1);
}

/// A blow is priced with its AvD against the armor it lands on, so an
/// artifact whose AvD harvest came back empty prices every swing as if armor
/// did not matter.
///
/// A floor, not a count: the wiki adds weapons. At harvest there were 73
/// weapons and 24 bolt spells, each across the 17 published sub-groups.
#[test]
fn every_weapon_has_an_avd_against_every_published_armor() {
    let Some(conn) = codex() else { return };
    let count = |sql: &str| rows(&conn, sql).first().and_then(|n| n.parse::<i64>().ok());
    let weapons = count("SELECT CAST(COUNT(*) AS TEXT) FROM weapons");
    assert!(weapons >= Some(60), "weapons: {weapons:?}");
    let short = rows(
        &conn,
        "SELECT w.name FROM weapons w
          WHERE (SELECT COUNT(*) FROM attack_avd a
                  WHERE a.attack = w.name AND a.kind = 'weapon' AND a.avd IS NOT NULL) <> 17
          ORDER BY w.name",
    );
    assert!(short.is_empty(), "weapons without all 17 AvDs: {short:?}");
}

/// Hunt risk counts deaths by crit, so an artifact whose crit harvest came
/// back empty -- or lost its fatal entries -- prices every hit as survivable.
/// A floor: at harvest there were 2,394 entries across 21 tables, 326 fatal.
#[test]
fn every_damage_type_has_its_crits_and_some_kill() {
    let Some(conn) = codex() else { return };
    let count = |sql: &str| rows(&conn, sql).first().and_then(|n| n.parse::<i64>().ok());
    let tables = count("SELECT CAST(COUNT(DISTINCT type) AS TEXT) FROM crit_ranks");
    assert!(tables >= Some(20), "crit tables: {tables:?}");
    let fatal = count("SELECT CAST(COUNT(*) AS TEXT) FROM crit_ranks WHERE fatal = 1");
    assert!(fatal >= Some(300), "fatal crits: {fatal:?}");
}

/// "You are already standing." answers `stand`; read as a missing exit, it
/// closed a good door on a walker (2026-12-25).
#[test]
fn already_standing_is_not_a_missing_exit() {
    let Some(conn) = codex() else { return };
    let already = rows(
        &conn,
        "SELECT pattern FROM failure_patterns WHERE pattern LIKE '^You are already%'",
    );
    assert_eq!(already.len(), 1, "{already:?}");
    for posture in [" standing", " kneeling"] {
        assert!(already[0].contains(posture), "{posture}: {already:?}");
    }
}

/// One command does not cross the fog into the Rift, and neither does waiting:
/// each way in is walked until the game says the character came apart.
#[test]
fn the_fog_is_walked_until_it_lets_go() {
    let Some(conn) = codex() else { return };
    let walked = rows(
        &conn,
        "SELECT to_uid || ' ' || command FROM connector_steps
          WHERE connector_id = 'sphere:rift' AND action = 'repeat'
            AND 'You feel every shred of yourself torn to tiny pieces and reformed...'
                LIKE expect || '%'
          ORDER BY 1",
    );
    assert_eq!(walked, ["4566001 north", "4567001 west", "4568001 east"]);
}

/// What the ring in the Hill of Ice says to a character with both hands full.
#[test]
fn a_hand_to_free_is_hands_full() {
    let Some(conn) = codex() else { return };
    let full = rows(
        &conn,
        "SELECT pattern FROM failure_patterns WHERE class_id = 'hands-full'",
    );
    assert!(
        full.iter().any(|p| regex::Regex::new(p)
            .unwrap()
            .is_match("You will need to free up a hand first.")),
        "{full:?}"
    );
}

/// A bounty's gem is looked up by the name the game gives it, without its
/// article, and a gem of one place must not also say `Any`.
#[test]
fn gems_say_which_region_they_are_found_in() {
    let Some(conn) = codex() else { return };
    let regions = |gem: &str| {
        rows(
            &conn,
            &format!("SELECT region FROM gem_regions WHERE gem = '{gem}'"),
        )
    };
    assert_eq!(regions("glossy black doomstone"), ["The Rift"]);
    assert_eq!(regions("uncut emerald"), ["Any"]);
    let both = rows(
        &conn,
        "SELECT gem FROM gem_regions GROUP BY gem HAVING count(*) > 1 AND sum(region = 'Any') > 0",
    );
    assert!(both.is_empty(), "{both:?}");
    assert_eq!(
        regions("beige clam shell"),
        ["River's Rest", "Solhaven"],
        "the page writes a note after this name"
    );
    let not_names = rows(
        &conn,
        "SELECT gem FROM gem_regions
          WHERE gem GLOB 'a *' OR gem GLOB 'an *' OR gem GLOB 'some *'
             OR gem GLOB '*[()|]*' OR instr(gem, char(39, 39)) > 0",
    );
    assert!(not_names.is_empty(), "{not_names:?}");
}

/// A recovery on a road nobody publishes is never run, and one for a failure
/// class nobody knows is never asked for. Both look complete in the table.
#[test]
fn every_recovery_answers_a_known_failure_on_a_published_edge() {
    let Some(conn) = codex() else { return };
    let lost = rows(
        &conn,
        "SELECT r.from_uid || ' -> ' || r.to_uid || ' ' || r.command || ': ' || r.class_id
           FROM edge_recovery_steps r
          WHERE NOT EXISTS (SELECT 1 FROM edges e
                             WHERE e.from_uid = r.from_uid AND e.to_uid = r.to_uid
                               AND e.command = r.command)
             OR NOT EXISTS (SELECT 1 FROM failure_classes c WHERE c.id = r.class_id)",
    );
    assert!(lost.is_empty(), "recoveries nothing can reach: {lost:?}");
    let unbounded = rows(
        &conn,
        "SELECT CAST(seq AS TEXT) FROM edge_recovery_steps
          WHERE action = 'cycle' AND attempts <= 0",
    );
    assert!(unbounded.is_empty(), "steps with no bound: {unbounded:?}");
}

/// The crown door's patterns against lines the game sent, the answers that
/// mean it did not work included: a step that takes one of those goes on to
/// say the name to a shut door.
#[test]
fn the_crown_doors_steps_know_its_answers() {
    let Some(conn) = codex() else { return };
    let patterns = |column: &str| -> Vec<regex::Regex> {
        rows(
            &conn,
            &format!("SELECT {column} FROM edge_recovery_steps ORDER BY from_uid, to_uid, seq"),
        )
        .iter()
        .map(|p| regex::Regex::new(p).expect("every pattern compiles"))
        .collect()
    };
    let (expect, again) = (patterns("expect"), patterns("again"));
    let answers = [
        (
            "Slowly, the stone ring surrounding the crown rotates, finally stopping with the tine set with the milky white stone aligned with the word 'Piety'.",
            "Slowly, the stone ring surrounding the crown rotates, finally stopping with the tine set with the dull grey stone aligned with the word 'Piety'.",
        ),
        (
            "You reach out to touch the crown.  As your fingertips trace the outlines of the drakes worked into its surface, it flares blindingly and a tremendous surge of energy flows into you.",
            "You touch the crown.  It feels hot.",
        ),
        (
            "A deep grinding sound rumbles through the howl of the winds.  Slowly, the stone door begins to rise, drawing upwards into the top of its frame.",
            "A deep grinding sound rumbles through the howl of the winds.  Slowly, the door begins to close, creeping downwards from the top of its stone frame.  Within a short time, it has closed completely, sealing the entrance into the mountain.",
        ),
    ];
    assert_eq!(expect.len(), answers.len());
    for (step, (worked, did_not)) in expect.iter().zip(answers) {
        assert!(step.is_match(worked), "{step} misses {worked:?}");
        assert!(!step.is_match(did_not), "{step} takes {did_not:?}");
    }
    assert!(again[0].is_match(answers[0].1), "a wrong pair turns again");
    for (pair, right) in [
        ("reflective glass stone aligned with the word 'Honor'", true),
        ("clear crystal stone aligned with the word 'Truth'", true),
        ("flawless silver stone aligned with the word 'Faith'", true),
        ("dull grey stone aligned with the word 'Humility'", true),
        ("veil iron stone aligned with the word 'Courage'", true),
        ("clear crystal stone aligned with the word 'Honor'", false),
        ("veil iron stone aligned with the word 'Faith'", false),
    ] {
        let turned = answers[0]
            .0
            .replace("milky white stone aligned with the word 'Piety'", pair);
        assert_eq!(expect[0].is_match(&turned), right, "{turned}");
    }
    assert!(!expect[1].is_match("You touch the crown.  It feels ice-cold."));
    assert!(!expect[2].is_match("You say, \"Aenatumgana.\""));
    let priced = rows(
        &conn,
        "SELECT send || ': ' || price FROM edge_recovery_steps WHERE price <> ''",
    );
    assert_eq!(priced, ["touch crown: all your mana"]);
}
