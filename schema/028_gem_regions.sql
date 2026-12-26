-- World, slice 28: which part of the world a gem is found in.
--
-- A gem bounty names a gem and a town's dealer, and nothing says where to
-- hunt for it. Some gems turn up anywhere; others belong to one region, and a
-- hunter elsewhere may look for one forever. gswiki's "Gem" page says a gem
-- task can bring a Rift gem up outside the Rift, so a region is where to look
-- first, not proof that a gem is nowhere else.
--
-- From gswiki's "List of gems", which players keep. It is a region, not a
-- creature or a room, and it is only as good as that page: a gem the page
-- gives no place for has no row here, which means "not known", never "found
-- nowhere".
CREATE TABLE gem_regions (
    -- As an item's name has it, without its article: `glossy black doomstone`.
    gem     TEXT NOT NULL COLLATE NOCASE,
    -- As the page names it: `The Rift`, `Elven Nations`. `Any` is everywhere.
    region  TEXT NOT NULL,
    PRIMARY KEY (gem, region)
) WITHOUT ROWID;
