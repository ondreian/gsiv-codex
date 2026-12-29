-- World, slice 31: how hard a creature usually swings.
--
-- `creature_attacks` gives each attack's range, and a range's top is a boosted
-- swing: an infernal death knight is listed to 645, which is Spirit Strike's
-- +75 on a swing of about 550. A client that prices a fight wants the usual
-- one. This is the middle roll the game printed, over creatures not yet hurt,
-- because a wounded one swings weaker.
--
-- `swings` is how many were seen. A row with one or two is a hint.
CREATE TABLE creature_swings (
    creature TEXT    PRIMARY KEY REFERENCES creatures(name) ON DELETE CASCADE,
    usual_as INTEGER NOT NULL,
    swings   INTEGER NOT NULL CHECK (swings > 0)
);
