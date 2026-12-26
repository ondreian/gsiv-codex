-- "You are already standing." answers `stand`, not a move.
--
-- lich's move() reads any "You are already ..." as "no such exit", with one
-- exception. A walker that sends `stand` and then `go door` hears the answer
-- to the first while it waits on the second, and avoids a good door.
--
-- Seen on GST 2026-12-25 in room 4562001: `go door` avoided twice, 12 seconds
-- apart, each time on "You are already standing.". The first left no route to
-- 7000. In 63 recorded sessions the game says "You are already" 1,224 times: 1,182
-- "standing.", 42 "kneeling.", nothing else.
--
-- Here rather than in 061_failure_patterns.tsv, which is regenerated from
-- lich's move(). Still one lookahead, still read as two tests.
UPDATE failure_patterns
   SET pattern = '^You are already(?!(?: as far away as you can get| standing| kneeling))'
 WHERE class_id = 'no-such-exit'
   AND pattern = '^You are already(?! as far away as you can get)';
