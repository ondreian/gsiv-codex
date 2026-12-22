# Game mechanics, as far as we know them

Facts about GemStone IV that a client must respect but that no table here
holds yet. Each says where it comes from and how sure we are:

- **measured**: seen in session logs or tested on GST, with the count;
- **wiki**: gswiki, by page name;
- **lich**: lich-5 or Shiva source;
- **player**: a player's account (Benjamin), not yet checked against a log.

A player account is a lead, not a measurement. When a log or a trial
contradicts any of these, the log wins: fix the line and say what changed.
Where a fact wants to be data (a flag on a creature, a column on a guild),
it belongs in a table and this line becomes a pointer to it.

## Sessions

- **The idle clock is 30.0 minutes of no client input**; the game warns once
  at 27.0 with `YOU HAVE BEEN IDLE TOO LONG.  PLEASE RESPOND.` and closes the
  session 3.0 minutes later. It counts our input, not socket traffic: the
  server prompts every 10-75 s regardless, and a session that sent 1,922
  commands died on the same clock as one that sent five. *Measured*, twelve
  sessions over three days, identical each time.
- **A session dies with its socket.** The game logs the character out when
  the TCP connection drops; there is no reattach, and each login key works
  once. *Player.*

## Combat rolls

- **The AS/DS d100 is flat 1-100**, not open-ended. *Player.*
- **SMRv2 maneuver rolls are open-ended at both ends**, by ±5, so an outcome
  can fall outside the nominal range: logs show
  `[SMR result: 83 (Open d100: -16, Bonus: 10)]`. *Measured* (the line
  format), *player* (the ±5). Don't clamp an SMR model to 1-100.
- **How a body dies depends on its armour.** Plate with damage reduction
  ("Redux", shown by `COMBATANT DEFENSE`) is rarely critted to death; a
  robed caster very likely is. Crits and HP attrition are both real paths.
  *Player.*

## Reach, stealth and maneuvers

- **A flying creature cannot be hit in melee until it swoops to attack.**
  Ranged and thrown attacks, and some maneuvers (cheapshot kneebash), can
  strike first. A capped plate warrior against war griffins is risky in
  melee and much safer opening with thrown weapons. Neither lich-5 nor this
  codex marks which creatures fly. *Player.*
- **"Rehiding Enabled" is silent strike**: used from hiding, the attacker
  tries to stay hidden. Carriers: the maneuvers subdue, cutthroat,
  eviscerate and waylay; the feats Silent Strike and throw poison. *Player.*
- **UAC differs by stealth.** Visible, it is jabs until good positioning or
  a follow-up offer, tier I-III (crit 1-5, 4-8, 7-11). From hiding ("You
  leap from hiding to strike!") it is one aimed strike at a body part
  (punch head to kill, grapple neck to stun, kick legs to knock down), no
  jabs; the Ambush skill raises the chance of hitting the aimed part, by no
  published number. RT: jab 2, punch and grapple 3, kick 4. *Wiki* (Unarmed
  combat; Ambush), *player*.
- **Sneaking (617) and Natural Colors (601)** raise hiding a long way: one
  character's raw hide went from 336 to 620. *Measured* (`COMBATANT
  DEFENSE`, one character).
- **Martial stances** (Whirling Dervish, Duck and Weave, Slippery Mind):
  one active at a time, activating replaces; reuse within 5 minutes triples
  the stamina cost (30 to 90). A stance-wrapped ambush goes out as one
  batch, `cman derv`, `ambush`, `cman duck`, without waiting on replies, so
  the offensive stance is up for the blow and the defensive one before the
  foe acts. *Lich* (Shiva `util/martial-stance.rb`), *player*.
- **Scale Armor Proficiency** (Warriors and Rogues, 30+): passive, +15%
  evasion DS, +5% evade, martial stances cost 0. *Wiki.* Because FORCERT's
  surcharge is a percent of base, a zero base makes FORCERT stance swaps
  free too. *Player*, consistent with Shiva's rogue swapping around every
  blow.
- **FORCERT** lets setups run inside roundtime: 10/35/75/125 ranks of
  Multi-Opponent Combat give 1-4 uses; stamina +35%, rising 10% per use.
  Opt in per command (`FORCERT`) or by toggle (`CMAN FORCERT`, `SHIELD
  FORCERT`). Still bounded by type-ahead. *Player.*
- **Reaction techniques** (`clobber`, `overpower`, `radialsweep`,
  `reactiveshot`, `reversestrike`, `riposte`, `spinkick`) take a target,
  cost no stamina and work in self-inflicted roundtime, but need a trigger:
  a recent parry for riposte and clobber, a recent evade for spinkick and
  reactiveshot, any evade, block or parry for the other three, made in an
  aggressive stance. Without one: "You were unable to find any targets that
  meet <Name>'s reaction requirements." *Wiki* (Category:Reaction skills),
  corrected by *measured*: the wiki reads as "no target", and `weapon
  riposte` answers "Riposte what?".
- **Swarms are per body.** Force on Force counts the foes on you, and
  creatures split attacks evenly across a group, so four foes on two people
  is not four on one. *Player.*

## Injuries

- **"You can't think clearly enough to prepare a spell!"** is a rank-2 or
  worse wound to the head or nervous system, not stun; rank 1 still casts.
  It lasts until healed. *Measured* (seen with stun false and a clear mind),
  *player* (the cause and threshold).

## Bounties

- **Taking a bounty starts a 15-minute cooldown**, pushed as
  `<dialogData id='Cooldowns'><progressBar text="Next Bounty" time='00:15:00'/>`;
  removing one starts none. *Measured*, one character.
- **Taskmasters assign bounties for their own region.** Moonsedge work comes
  from the Icemule guild; the Landing taskmaster gave an escort instead.
  This codex does not yet record which region each guild serves. *Player*,
  one character.
- **Ascension bounties are opted into at the Headmaster**, not the
  taskmaster: `ASK HEADMASTER ABOUT ASCENSION REQUIRE|BAN|BOTH`, level 100+.
  *Wiki* (Adventurer's Guild).
- **Grouped characters each earn their own credit** for a group kill, and
  the shared-bounty timer runs independently of a character's own. A shared
  bandit task finishes in half the time or less, so two sharing produce
  about four times the solo rate. Two characters who drew the same bounty
  can work it together for free; putting a character with none on it costs
  one of the holder's shares, about three per bounty (unverified), reset
  with the task. The gain stops where levels are too far apart for the same
  creatures to suit both. *Player.*
- **Bounties never ask for a creature more than 10 levels below you**, and
  farming more than 5 below is rarely worth the time. *Player.*
- **Bandits need survivability, not a profession**: roughly 101 Dodge ranks,
  or a group. Shiva restricts them to rogues and warriors only because the
  pure case was never written. *Player*, *lich*.

## Loot

- **Loot pressure belongs to an area**: drops there degrade as anyone loots
  it, and moving elsewhere relieves it. *Player.*
- **The loot cap is per character and weekly.** gswiki's Loot cap page
  still says per account and monthly and notes only "updated 1/16/26".
  Amounts and reset time are unknown; learn them from where a character's
  loot tapers. *Player* over *wiki*.

## Tokens and tolls

- **Wehnimer's West Gate** charges 5 silver inbound only, waived for Landing
  citizens; pay with `give guard 5`. When the guard is on break at the pub
  there is no toll. Already data: `085_toll_gates.sql`. *Player* (the break).
- **The giant's boot** (Kobold Village King's Loo to South River Road):
  `put <token> in giant's boot`, then `go giant's boot`. The token is used up
  every crossing: a crystal amulet (anyone; lich buys one at the alchemist)
  or sun-washed driftwood (River's Rest citizens only). Not modelled:
  driftwood's source and price are unknown. *Player*, *lich*.
- **Urchin access is a character flag**, not an item: nothing in inventory
  or the room shows it. `URCHIN STATUS` reports when it lapses; without it,
  `urchin guide <keyword>` answers "Where are you trying to go?", the same
  answer as a misspelt verb. *Measured* (urnon
  `docs/urchin-guide-observed.md`), *player* (works nearly everywhere in
  town).

## Places

- **Rest base: [Wyrwood Retreat, Inner Garden]**, uid 1301203 (lich 18698),
  outside Wehnimer's Landing, private property tagged `pp:oberwood`: Shiva's
  default base. Whether every character can enter it is unverified. *Lich*
  (Shiva `util/base.rb`).
