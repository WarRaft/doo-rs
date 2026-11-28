# doo-rs

Reader and writer for what a Warcraft III map places: its doodads and
destructables, `war3map.doo`, and its units, buildings, items and start
locations, `war3mapUnits.doo`. The two files share their header, how a
thing is placed and item drops, so one crate reads both; which one a file
is, its name says (`FileKind::of`: `war3mapUnits.doo` is units). A
library, a small CLI and text forms; the [wc3-rs](../wc3-rs) editor
opens both as that text.

Reading and writing are exact, and so are the text forms, on every map
of the game and the corpus: 208 maps, 681 458 doodads, 34 469 units.

## Format

Little-endian. Both files start with:

| type | field |
|---|---|
| char[4] | `W3do` |
| u32 | version: 7 Reign of Chaos, 8 The Frozen Throne, 13 Reforged 2.0 |
| u32 | subversion: 9 (or 7) Reign of Chaos, 11 The Frozen Throne |
| u32 | the number of things placed |

and place each thing the same way (`Placement`):

| type | field |
|---|---|
| char[4] | its type (`LTlt`, `hfoo`, `sloc` a start location; `uDNR` `bDNR` `iDNR` random ones) |
| u32 | variation |
| f32 × 3 | x, y, z |
| f32 | angle, radians |
| f32 × 3 | scale x, y, z |
| char[4] | (1.32) skin |
| u32 | (version 13) its group |

**Item drops** (`ItemSet`): a u32 count of sets, each a u32 count of
items, each an id and a chance (u32, percent).

### war3map.doo

After the placement:

| type | field |
|---|---|
| u8 | flags: 0 invisible and walkable, 1 visible and walkable (a destructable then can't be destroyed), 2 normal |
| u8 | life: percent; out of 255 from 1.32 |
| i32 | (version 8) the random item table it drops from, -1 none |
| sets | (version 8) its item drops |
| u32 | (version 13) a number no one names |
| i32 | World Editor's number for it |
| f32 × 2, u32 + lights | (version 13) roll, pitch; its lights, each: index, casts shadows (u32), colour (u8 × 4), intensity, shadows' start and end, quadratic and linear falloff, damping (f32) |

Then the doodads the terrain places (cliffs, ramps): u32 version (0),
u32 count, each an id, u32 variation, u32 x and y on the terrain's grid.

### war3mapUnits.doo

After the placement:

| type | field |
|---|---|
| u8 | flags: World Editor writes 2, the game ignores it |
| u32 | owner: 0 for Player 1 |
| u8 × 2 | unknown (maps have 0) |
| i32 × 2 | hp, mana: -1 the type's default |
| i32 | (subversion 11) the random item table it drops from, -1 none |
| sets | item drops |
| u32 | a gold mine's gold (12500 by default) |
| f32 | target acquisition: -1 normal, -2 camp |
| u32 | a hero's level, 1 for the rest |
| u32 × 3 | (subversion 11) a hero's strength, agility, intelligence; 0 the default |
| u32 + (u32, char[4]) | inventory: slot (from 0) and item |
| u32 + (char[4], u32, u32) | abilities changed: id, autocast on (1) or off, level |
| u32 | how it's random, then: 0 — 3 bytes level (24 bits, -1 any) and a byte item class; 1 — u32 random group (`war3map.w3i`), u32 its column; 2 — u32 count, each an id and a chance |
| i32 | custom color: -1 none, 0 red ... |
| i32 | a waygate's destination: a region's number (`war3map.w3r`), -1 none |
| i32 | World Editor's number for it |
| f32 × 2, u32 + lights | (version 13) roll, pitch, lights, as a doodad's |

**Random.** A random unit (`uDNR`, `bDNR`, `iDNR`) is always 1 or 2 in
the corpus. A unit that isn't random has 0 and its 4 bytes, or anything
else and nothing after it: Reign of Chaos maps have -1 (3 748 units),
The Frozen Throne ones -1 too (324) and other values (10). The game
reads past it the same way; `Random::None` keeps the value.

**Random types** (`RandomType`). A unit's type can stand for a random
object: `uDNR`, `bDNR`, `iDNR` (a unit, a building, an item from a
random group or a table of its own), or four characters by level and
class: `Y`; the type (`Y` any; an item's class `i` permanent, `j`
charged, `k` power-up, `l` artifact, `m` purchasable, `n` campaign, `o`
miscellaneous, as `Random::Any`'s class 1 to 7); `U` a unit, `B` a
building, `I` an item; the level, `/` any, else `0` + the level (`0`
level 0, `:` 10, `?` 15). `YYU:` a random unit of level 10, `YYB/` a
random building (one has no level or type), `YkI:` a random power-up of
level 10. The level is ASCII 48 + the level (w3x-spec's `unitsDoo.md`);
XGM's table that has `0` level 1 and `:` level 10 can't be both. None
of the corpus's maps has one.

**Layout.** Since 1.32 (`war3map.w3i` version 31 and up) every thing
placed has a skin, and a doodad's life is out of 255: `Layout::from_w3i`.
Without the w3i, `parse_*_any` tries the older layout, then 1.32's. The
maps at hand are all older; 1.32's is checked by tests only.

## Text

`text::to_text` and `text::from_text`, by the file's name. BNI: a
header section (`[doodads]` or `[units]`: the versions), then a section
per thing placed, in file order (`[doodad]` and `[special]`, or
`[unit]`):

```ini
[units]
version=8
subversion=11

[unit]
id=Hpal
variation=0
x=128
y=-64
z=0
angle=4.712389
scale=1,1,1
flags=2
player=1
unknown=0,0
hp=-1
mana=-1
item_table=-1
set=100,rde1
gold=12500
target_acquisition=-1
level=3
stats=20,15,18
item=0,ratf
ability=AHhb,1,2
random=any,0,0
color=-1
waygate=-1
number=7
```

`set=chance,id,...` is one set of drops; `random=any,level,class`,
`random=group,group,position`, `random=table` with a `choice=chance,id`
line per choice, or `random=none,value`. `skin` only in the 1.32 layout,
`item_table` and `stats` only where the versions have them; version 13's
`group`, `roll`, `pitch`, a `light=index,shadows,r,g,b,a,intensity,start,end,quadratic,linear,damping`
line per light, and a doodad's `unknown13`, only in version 13. A field left
out takes World Editor's default (`Unit::new`). The biggest file at hand
(150 000 lines of text) reads back in 0.2 s.

## CLI

```sh
doo-rs war3map.doo [war3map.w3i]                  # read and write back: a check
doo-rs --text war3mapUnits.doo [war3map.w3i]      # the text form
doo-rs --from-text map.ini war3map.doo [war3map.w3i]
```

## Tests

```sh
cargo test
DOO_CORPUS=<folder of map folders> cargo test --release corpus -- --ignored
```
