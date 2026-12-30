-- World, slice 31: whether a creature has a body.
--
-- From the `otherclass` tags in lich-5's creature files, harvested alongside
-- `creatures` by `codex creatures`:
--
--   1        tagged `Non-corporeal undead`
--   0        tagged `Living` or `Corporeal undead`
--   no row   unknown: no tag, or only tags that say nothing about a body
--            (`Magical`, `Extraplanar`, `Element-based`, `Undead`, ...)
--
-- So read it through a LEFT JOIN and keep the NULL: an elemental nobody has
-- classed is not known to have a body.
--
-- A table of its own rather than a column on `creatures`, so the rows already
-- there do not all change to say one new thing.
CREATE TABLE creature_bodies (
    creature TEXT    PRIMARY KEY REFERENCES creatures(name) ON DELETE CASCADE,
    bodiless INTEGER NOT NULL CHECK (bodiless IN (0, 1))
);
