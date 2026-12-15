# doo-rs

Reader, writer and text forms of what a map places: doodads and
destructables (`war3map.doo`) and units, buildings, items, start locations
(`war3mapUnits.doo`). They share header, placement and item drops, so one
crate reads both; the file name decides which (`FileKind::of`). The
[wc3-rs](../wc3-rs) editor opens both as text.

## At a glance

- **Code:** `src/lib.rs` (`Placement`, `ItemSet`, `Random`, `RandomType`,
  `Layout::from_w3i`, `parse_*`, `parse_*_any`, `Unit::new`), `src/text.rs`
  (`to_text`, `from_text` by file name), `src/main.rs` (CLI: `doo-rs file
  [war3map.w3i]` check; `--text`; `--from-text map.ini file [w3i]`).
- **Build / test:** `cargo test`; `DOO_CORPUS=<folder of map folders> cargo
  test --release corpus -- --ignored`. Exact (binary and text) on 208 maps:
  681 458 doodads, 34 469 units. The biggest file (150 000 text lines)
  reads back in 0.2 s.

## Rules

- **Layout from the w3i:** since 1.32 (w3i version 31+) everything has a
  skin and a doodad's life is out of 255 (`Layout::from_w3i`). Without the
  w3i, `parse_*_any` tries the older layout, then 1.32's. All maps at hand
  are older; 1.32 is checked by tests only.
- **A non-random unit's random field** is 0 and its 4 bytes, or anything
  else with nothing after it (RoC maps: -1, 3 748 units; TFT -1, 324, and
  other values, 10). The game reads past it the same way; `Random::None`
  keeps the value.
- A field left out of the text takes World Editor's default (`Unit::new`).

## Reference: shared

Little-endian. Header: char[4] `W3do`; u32 version (7 RoC, 8 TFT, 13
Reforged 2.0); u32 subversion (9 or 7 RoC, 11 TFT); u32 count.

Placement: char[4] type (`LTlt`, `hfoo`, `sloc` start location; `uDNR`
`bDNR` `iDNR` random); u32 variation; f32 x, y, z; f32 angle (radians);
f32 scale x, y, z; (1.32) char[4] skin; (v13) u32 group.

Item drops (`ItemSet`): u32 set count; each u32 item count; each id and
u32 chance (percent).

## Reference: war3map.doo

After the placement: u8 flags (0 invisible and walkable, 1 visible and
walkable — a destructable then can't be destroyed, 2 normal); u8 life
(percent; of 255 from 1.32); (v8) i32 random item table (-1 none) and item
sets; (v13) u32 unnamed; i32 World Editor's number; (v13) f32 roll, pitch,
u32 + lights (index, casts shadows u32, colour u8 × 4, intensity, shadow
start and end, quadratic and linear falloff, damping f32).

Then terrain doodads (cliffs, ramps): u32 version (0), u32 count, each id,
u32 variation, u32 x and y on the terrain grid.

## Reference: war3mapUnits.doo

After the placement:

| type | field |
|---|---|
| u8 | flags: WE writes 2, the game ignores it |
| u32 | owner: 0 for Player 1 |
| u8 × 2 | unknown (0) |
| i32 × 2 | hp, mana: -1 the type's default |
| i32 | (subversion 11) random item table, -1 none |
| sets | item drops |
| u32 | gold mine's gold (12500 default) |
| f32 | target acquisition: -1 normal, -2 camp |
| u32 | hero level, 1 for others |
| u32 × 3 | (subversion 11) hero str, agi, int; 0 default |
| u32 + (u32, char[4]) | inventory: slot (from 0), item |
| u32 + (char[4], u32, u32) | abilities changed: id, autocast on (1)/off, level |
| u32 | random kind, then: 0 — 3 bytes level (24 bits, -1 any) and a byte item class; 1 — u32 random group (w3i), u32 column; 2 — u32 count, each id and chance |
| i32 | custom colour: -1 none, 0 red ... |
| i32 | waygate destination: a region number (w3r), -1 none |
| i32 | WE's number |
| f32 × 2, u32 + lights | (v13) roll, pitch, lights as a doodad's |

**Random types** (`RandomType`): `uDNR`, `bDNR`, `iDNR` (unit, building,
item from a random group or its own table), or four characters by level
and class: `Y`; type (`Y` any; an item's class `i` permanent, `j` charged,
`k` power-up, `l` artifact, `m` purchasable, `n` campaign, `o` misc —
`Random::Any`'s class 1–7); `U` unit, `B` building, `I` item; level `/`
any, else ASCII 48 + level (`0` level 0, `:` 10, `?` 15). `YYU:` random
unit of level 10, `YYB/` random building, `YkI:` random power-up of level
10. Level per w3x-spec `unitsDoo.md` (XGM's table can't be right). None in
the corpus.

## Reference: text

BNI: a header section (`[doodads]` or `[units]`: versions), then a section
per thing in file order (`[doodad]` and `[special]`, or `[unit]`).

```ini
[unit]
id=Hpal
x=128
y=-64
angle=4.712389
scale=1,1,1
player=1
hp=-1
set=100,rde1
level=3
stats=20,15,18
item=0,ratf
ability=AHhb,1,2
random=any,0,0
number=7
```

`set=chance,id,...` one drop set; `random=any,level,class`,
`random=group,group,position`, `random=table` with `choice=chance,id`
lines, or `random=none,value`. `skin` only in the 1.32 layout;
`item_table` and `stats` where versions have them; `uprooted=1` for an
Ancient that starts uprooted (the owner's high half in the file); v13's `group`, `roll`,
`pitch`, `light=index,shadows,r,g,b,a,intensity,start,end,quadratic,linear,damping`
and a doodad's `unknown13` only in v13.
