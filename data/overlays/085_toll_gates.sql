-- Gates that charge to pass.
--
-- Measured 2026-09-16, walking a character into Wehnimer's from the west:
--
--   > go gate
--   The town guard steps in front of you and says, "Excuse me, sir, there's an
--   entrance fee to use this gate.  Five silvers please."
--
-- The mapdb records this as an ordinary exit, because to Lich it is one: it
-- walks people through and lets the guard sort it out. A router that plans
-- ahead cannot, and a character routed through a gate they cannot pay for is
-- stopped by somebody standing in front of them with no idea why the plan
-- thought that was a road.
--
-- Five silver is not much, which is exactly why it is worth publishing: a
-- character carrying four is not obviously broke, and the failure looks like a
-- map error rather than an empty pocket.
--
-- Only the gate that was measured. Other towns have guards and other gates
-- have fees; none of them have been walked into and asked, and a guessed toll
-- would route people around a gate that is free.
--
-- Citizens of the Landing pass free (Benjamin), so the fee is waived for
-- anyone whose citizenship is Wehnimer's Landing. urnon probes CITIZENSHIP at
-- login; a character never probed pays, which is the safe way round -- the
-- other way routes somebody with no silver into a guard's outstretched hand.
--
-- When the guard is on break at the pub there is no toll (Benjamin), and
-- `give guard 5` finds nobody to give to.
INSERT OR IGNORE INTO conditions(id, description) VALUES
  ('is-citizen:wehnimers-landing', 'the character is a citizen of Wehnimer''s Landing');
INSERT OR IGNORE INTO condition_terms(condition_id, grp, seq, subject, key, op, value) VALUES
  ('is-citizen:wehnimers-landing', 0, 0, 'stat', 'citizenship', 'eq', 'Wehnimer''s Landing');

INSERT OR REPLACE INTO edge_costs(from_uid, to_uid, command, resource, amount, waived_by) VALUES
  (9010, 7006, 'go gate', 'silver', 5.0, 'is-citizen:wehnimers-landing');

-- Paid before the move: the prelude `pay-the-west-gate` (vocabulary 045) gives
-- the guard five silver ahead of `go gate`. Found 2026-09-28: without it a
-- walker sent `go gate` into the guard nine times with ten silver in hand.
INSERT OR IGNORE INTO edge_preludes(from_uid, to_uid, command, prelude_id) VALUES
  (9010, 7006, 'go gate', 'pay-the-west-gate');
