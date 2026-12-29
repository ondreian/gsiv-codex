-- The Empyrean Onslaught's five creatures, where the harvest has no number.
--
-- Read off one evening's fights with them in Moonsedge on the test server.
--
-- max_hp is the game's own `maxhealth` on each creature's status tag, the same
-- on every one met: 28 diviners, 37 engineers, 24 auramancers, 25 pegasi. The
-- harvest had 361 for the auramancer. The control agrees: 23 plunderers all read
-- 450, as harvested.
--
-- An AS span runs from the lowest to the highest `AS: +N` printed under that
-- attack's own line. The samples are few, so read `hi` as the least it can be:
-- sword-breaker 19 swings, scimitar 2, warhammer 2, kick 2, bite 6, charge 3.
UPDATE creature_defenses SET max_hp = 360
 WHERE creature IN ('branded goliath diviner', 'radiant-eyed goliath auramancer');
UPDATE creature_defenses SET max_hp = 450 WHERE creature = 'burly goliath engineer';
UPDATE creature_defenses SET max_hp = 600 WHERE creature = 'tawny armor-clad pegasus';

INSERT INTO creature_attacks (creature, kind, ord, name, roll, lo, hi) VALUES
    ('masked goliath plunderer', 'physical_attacks', 0, 'Sword-breaker', 'as', 540, 567),
    ('masked goliath plunderer', 'physical_attacks', 1, 'Scimitar', 'as', 560, 560),
    ('burly goliath engineer', 'physical_attacks', 0, 'Warhammer', 'as', 563, 563),
    ('tawny armor-clad pegasus', 'physical_attacks', 0, 'Kick', 'as', 540, 546),
    ('tawny armor-clad pegasus', 'physical_attacks', 1, 'Bite', 'as', 432, 560);

UPDATE creature_attacks SET roll = 'as', lo = 503, hi = 550
 WHERE creature = 'tawny armor-clad pegasus' AND name = 'Plummeting Charge';
