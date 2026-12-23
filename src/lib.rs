//! Reader and writer for what a Warcraft III map places: its doodads and
//! destructables, `war3map.doo`, and its units, buildings and items,
//! `war3mapUnits.doo`. The two files share their header (`W3do`), how a
//! thing is placed ([`Placement`]) and item drops ([`ItemSet`]); which
//! one a file is, its name says ([`FileKind::of`]).
//!
//! ```no_run
//! use doo_rs::{Layout, parse_doodads};
//!
//! let bytes = std::fs::read("war3map.doo").unwrap();
//! let w3i = std::fs::read("war3map.w3i").ok();
//! let layout = w3i.as_deref().and_then(Layout::from_w3i).unwrap_or_default();
//! let file = parse_doodads(&bytes, layout).unwrap();
//! println!("{} doodads", file.doodads.len());
//! assert_eq!(file.to_bytes().unwrap(), bytes);
//! ```
//!
//! Since 1.32 every thing placed also has a skin, and a doodad's life is
//! out of 255, not 100: which game a map is for is in its `war3map.w3i`
//! ([`Layout::from_w3i`]). Reading and writing are exact. The format is
//! described in the README; for people, both files have a text form
//! ([`text`]).

pub mod text;

use parser_rs::bin::{Reader, Writer};
pub use parser_rs::{BinError, BinResult, Rawcode};

/// `W3do`.
pub const MAGIC: [u8; 4] = *b"W3do";

/// Which file it is, by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// `war3map.doo`: doodads and destructables.
    Doodads,
    /// `war3mapUnits.doo`: units, buildings, items, start locations.
    Units,
}

impl FileKind {
    /// `war3mapUnits.doo` (any case) is units; any other `.doo` doodads.
    pub fn of(name: &str) -> FileKind {
        let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
        if file.eq_ignore_ascii_case("war3mapUnits.doo") {
            FileKind::Units
        } else {
            FileKind::Doodads
        }
    }
}

/// Which fields a thing has: since 1.32, a skin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    /// Up to 1.31 (and 1.27a, the default when nothing says).
    #[default]
    Classic,
    /// 1.32 and later: a skin after the scale, a doodad's life out of 255.
    Skins,
}

impl Layout {
    /// The layout for a map whose `war3map.w3i` has format `version`: 31
    /// (1.32) and later have skins.
    pub fn from_w3i_version(version: u32) -> Layout {
        if version >= 31 { Layout::Skins } else { Layout::Classic }
    }

    /// The layout from a `war3map.w3i`'s bytes: its first four are its
    /// format version.
    pub fn from_w3i(w3i: &[u8]) -> Option<Layout> {
        let version = u32::from_le_bytes(w3i.get(..4)?.try_into().ok()?);
        Some(Layout::from_w3i_version(version))
    }

    /// The game versions it's for, in words.
    pub fn describe(self) -> &'static str {
        match self {
            Layout::Classic => "Reign of Chaos to 1.31",
            Layout::Skins => "1.32 and later",
        }
    }
}

/// Where and how a thing is placed: what both files start each one with.
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    /// Its type: a doodad's or destructable's (`LTlt`), a unit's,
    /// building's or item's (`hfoo`), `sloc` a start location; random
    /// ones are `uDNR`, `bDNR`, `iDNR`.
    pub id: Rawcode,
    pub variation: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Radians.
    pub angle: f32,
    pub scale: [f32; 3],
    /// Since 1.32 ([`Layout::Skins`]); [`Rawcode::NONE`] and not written
    /// before.
    pub skin: Rawcode,
}

impl Placement {
    /// `id` at `x`, `y`, unrotated, unscaled, no skin.
    pub fn new(id: Rawcode, x: f32, y: f32) -> Placement {
        Placement { id, variation: 0, x, y, z: 0.0, angle: 0.0, scale: [1.0; 3], skin: Rawcode::NONE }
    }

    fn numbers(&self) -> [f32; 7] {
        [self.x, self.y, self.z, self.angle, self.scale[0], self.scale[1], self.scale[2]]
    }
}

/// Numbers compare by their bits, so a NaN equals itself and equal
/// placements write equal bytes.
impl PartialEq for Placement {
    fn eq(&self, other: &Placement) -> bool {
        (self.id, self.variation, self.skin) == (other.id, other.variation, other.skin)
            && self.numbers().iter().zip(other.numbers()).all(|(a, b)| a.to_bits() == b.to_bits())
    }
}

/// One set of items a thing drops when it dies: one of them, by its
/// chance in percent.
pub type ItemSet = Vec<(Rawcode, u32)>;

/// A doodad's flags ([`Doodad::flags`]).
pub const DOODAD_FLAGS: [(u8, &str); 3] = [
    (0, "invisible, walkable"),
    (1, "visible, walkable"),
    (2, "normal"),
];

/// A light a thing carries (version 13, Reforged 2.0): which, whether
/// it casts shadows, its colour (as stored), intensity, the shadows'
/// start and end, its falloff (quadratic, linear) and damping.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Light {
    pub index: u32,
    pub shadows: u32,
    pub color: [u8; 4],
    pub intensity: f32,
    pub shadow_start: f32,
    pub shadow_end: f32,
    pub quadratic: f32,
    pub linear: f32,
    pub damping: f32,
}

/// What version 13 (Reforged 2.0) adds to a thing placed: its group, a
/// number no one names (a doodad's alone, after its item drops), its
/// roll and pitch, its lights. Empty before 13.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Reforged {
    pub group: u32,
    pub unknown: u32,
    pub roll: f32,
    pub pitch: f32,
    pub lights: Vec<Light>,
}

fn write_reforged_tail(w: &mut Writer, r: &Reforged) -> BinResult<()> {
    w.f32(r.roll);
    w.f32(r.pitch);
    w.count(r.lights.len())?;
    for l in &r.lights {
        w.u32(l.index);
        w.u32(l.shadows);
        w.bytes(&l.color);
        for f in [l.intensity, l.shadow_start, l.shadow_end, l.quadratic, l.linear, l.damping] {
            w.f32(f);
        }
    }
    Ok(())
}

fn read_reforged_tail(r: &mut Reader, out: &mut Reforged) -> BinResult<()> {
    out.roll = r.f32()?;
    out.pitch = r.f32()?;
    out.lights = r.list(36, |r| {
        Ok(Light {
            index: r.u32()?,
            shadows: r.u32()?,
            color: r.array()?,
            intensity: r.f32()?,
            shadow_start: r.f32()?,
            shadow_end: r.f32()?,
            quadratic: r.f32()?,
            linear: r.f32()?,
            damping: r.f32()?,
        })
    })?;
    Ok(())
}

/// One doodad or destructable.
#[derive(Debug, Clone, PartialEq)]
pub struct Doodad {
    pub placement: Placement,
    /// 0 invisible and non-solid, 1 visible and non-solid (a destructable
    /// then can't be destroyed), 2 normal ([`DOODAD_FLAGS`]); and 4: the
    /// height fixed, `placement.z` (without it the game 1.26 puts a
    /// doodad or destructable on the ground, under water too, whatever
    /// its z: tried in it).
    pub flags: u8,
    /// A percentage up to 1.31; out of 255 from 1.32.
    pub life: u8,
    /// Version 8: the map's random item table it drops from
    /// (`war3map.w3i`), -1 for none.
    pub item_table: i32,
    /// Version 8: the items it drops.
    pub item_sets: Vec<ItemSet>,
    /// World Editor's number for it, as the script names it.
    pub number: i32,
    /// Version 13's.
    pub reforged: Reforged,
}

/// A doodad the terrain places (cliff and ramp pieces).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Special {
    pub id: Rawcode,
    pub variation: u32,
    /// The terrain's grid: column and row (`war3map.w3e`).
    pub x: u32,
    pub y: u32,
}

/// A whole `war3map.doo`.
#[derive(Debug, Clone, PartialEq)]
pub struct Doodads {
    /// 7 Reign of Chaos, 8 The Frozen Throne (with item drops), 13
    /// Reforged 2.0 ([`Reforged`]).
    pub version: u32,
    /// 9 (or 7) Reign of Chaos, 11 The Frozen Throne.
    pub subversion: u32,
    pub layout: Layout,
    pub doodads: Vec<Doodad>,
    /// The special doodads' format version: 0.
    pub special_version: u32,
    pub specials: Vec<Special>,
}

/// How a unit is random ([`Unit::random`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Random {
    /// Any of a level (-1 any), and for an item its class (0 any, 1
    /// permanent, 2 charged, 3 power-up, 4 artifact, 5 purchasable, 6
    /// campaign, 7 miscellaneous).
    Any { level: i32, class: u8 },
    /// From the map's random group `group` (`war3map.w3i`), its column
    /// `position`.
    Group { group: u32, position: u32 },
    /// One of these, by its chance in percent.
    Table(Vec<(Rawcode, u32)>),
    /// Any other value: what World Editor leaves in a unit that isn't
    /// random (-1 in Reign of Chaos maps, anything in some others), with
    /// nothing after it. Kept as it is.
    None(u32),
}

/// What a random object's type stands for ([`RandomType`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RandomKind {
    Unit,
    Building,
    Item,
}

/// A placed unit's type that is a random object's. Four characters:
/// `Y`; the type (`Y` any; an item's class `i` permanent, `j` charged,
/// `k` power-up, `l` artifact, `m` purchasable, `n` campaign, `o`
/// miscellaneous); what it is (`U` a unit, `B` a building, `I` an item);
/// the level, `/` any, else `0` + the level (`0` level 0, `:` level 10,
/// `?` level 15). `YYU:` a random unit of level 10, `YYB/` a random
/// building (one has no level or type), `YkI:` a random power-up of
/// level 10. Or `uDNR` / `bDNR` / `iDNR`: a unit, a building or an item
/// from the map's random group or a table of its own ([`Random::Group`],
/// [`Random::Table`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RandomType {
    pub kind: RandomKind,
    /// An item's class as [`Random::Any`] numbers them: 0 any, 1
    /// permanent ... 7 miscellaneous. 0 for a unit or a building.
    pub class: u8,
    /// `None` for any.
    pub level: Option<u8>,
    /// `uDNR` / `bDNR` / `iDNR`: from a group or a table, not by level and
    /// class.
    pub listed: bool,
}

impl RandomType {
    /// The random object `id` stands for, `None` when it isn't one.
    pub fn parse(id: Rawcode) -> Option<RandomType> {
        let listed = |kind| Some(RandomType { kind, class: 0, level: None, listed: true });
        match &id.0 {
            b"uDNR" => return listed(RandomKind::Unit),
            b"bDNR" => return listed(RandomKind::Building),
            b"iDNR" => return listed(RandomKind::Item),
            _ => {}
        }
        let [y, class, kind, level] = id.0;
        if y != b'Y' {
            return None;
        }
        let kind = match kind {
            b'U' => RandomKind::Unit,
            b'B' => RandomKind::Building,
            b'I' => RandomKind::Item,
            _ => return None,
        };
        let class = match (kind, class) {
            (_, b'Y') => 0,
            (RandomKind::Item, b'i'..=b'o') => class - b'i' + 1,
            _ => return None,
        };
        let level = match level {
            b'/' => None,
            b'0'..=b'~' => Some(level - b'0'),
            _ => return None,
        };
        Some(RandomType { kind, class, level, listed: false })
    }

    /// Its four characters again.
    pub fn id(self) -> Rawcode {
        let kind = match self.kind {
            RandomKind::Unit => b'U',
            RandomKind::Building => b'B',
            RandomKind::Item => b'I',
        };
        if self.listed {
            return Rawcode([kind.to_ascii_lowercase(), b'D', b'N', b'R']);
        }
        let class = if self.class == 0 { b'Y' } else { b'i' + self.class - 1 };
        let level = self.level.map_or(b'/', |l| b'0' + l);
        Rawcode([b'Y', class, kind, level])
    }
}

/// One unit, building, item or start location.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub placement: Placement,
    /// World Editor writes 2 and the game ignores it.
    pub flags: u8,
    /// The owner: 0 for Player 1.
    pub player: u32,
    /// An Ancient that starts uprooted: 1 (the owner's high half in the
    /// file; World Editor's script orders it "unroot"). Else 0.
    pub uprooted: u16,
    /// Two bytes no one knows; maps have 0.
    pub unknown: [u8; 2],
    /// -1 is the type's default.
    pub hp: i32,
    pub mana: i32,
    /// Subversion 11: the map's random item table it drops from, -1 for
    /// none.
    pub item_table: i32,
    pub item_sets: Vec<ItemSet>,
    /// A gold mine's gold: 12500 by default.
    pub gold: u32,
    /// -1 normal, -2 camp, else a range.
    pub target_acquisition: f32,
    /// A hero's level; 1 for anything else.
    pub level: u32,
    /// Subversion 11: a hero's strength, agility and intelligence; 0 is
    /// the default.
    pub stats: [u32; 3],
    /// A hero's inventory: slot (from 0) and item.
    pub items: Vec<(u32, Rawcode)>,
    /// Abilities it starts with changed: id, autocast on (1) or off (0),
    /// level.
    pub abilities: Vec<(Rawcode, u32, u32)>,
    /// How it's random (`uDNR`, `bDNR`, `iDNR`); `Any { level: 0, class:
    /// 0 }`, stored as 0 bytes, for the others.
    pub random: Random,
    /// A custom color: -1 none, 0 red, 1 blue ...
    pub color: i32,
    /// A waygate's destination: a region's number (`war3map.w3r`), -1 none.
    pub waygate: i32,
    /// World Editor's number for it, as the script names it.
    pub number: i32,
    /// Version 13's (its `unknown` unused).
    pub reforged: Reforged,
}

impl Unit {
    /// A unit of type `id` at `x`, `y` for `player`, with World Editor's
    /// defaults.
    pub fn new(id: Rawcode, x: f32, y: f32, player: u32) -> Unit {
        Unit {
            placement: Placement::new(id, x, y),
            flags: 2,
            player,
            uprooted: 0,
            unknown: [0, 0],
            hp: -1,
            mana: -1,
            item_table: -1,
            item_sets: Vec::new(),
            gold: 12500,
            target_acquisition: -1.0,
            level: 1,
            stats: [0; 3],
            items: Vec::new(),
            abilities: Vec::new(),
            random: Random::Any { level: 0, class: 0 },
            color: -1,
            waygate: -1,
            number: 0,
            reforged: Reforged::default(),
        }
    }
}

/// A whole `war3mapUnits.doo`.
#[derive(Debug, Clone, PartialEq)]
pub struct Units {
    /// 7 Reign of Chaos, 8 The Frozen Throne, 13 Reforged 2.0.
    pub version: u32,
    /// 9 Reign of Chaos, 11 The Frozen Throne (item tables, hero stats).
    pub subversion: u32,
    pub layout: Layout,
    pub units: Vec<Unit>,
}

fn write_placement(w: &mut Writer, p: &Placement, layout: Layout) {
    w.rawcode(p.id);
    w.u32(p.variation);
    for n in p.numbers() {
        w.f32(n);
    }
    if layout == Layout::Skins {
        w.rawcode(p.skin);
    }
}

fn read_placement(r: &mut Reader, layout: Layout) -> BinResult<Placement> {
    let id = r.rawcode()?;
    let variation = r.u32()?;
    let (x, y, z, angle) = (r.f32()?, r.f32()?, r.f32()?, r.f32()?);
    let scale = [r.f32()?, r.f32()?, r.f32()?];
    let skin = if layout == Layout::Skins { r.rawcode()? } else { Rawcode::NONE };
    Ok(Placement { id, variation, x, y, z, angle, scale, skin })
}

fn write_sets(w: &mut Writer, sets: &[ItemSet]) -> BinResult<()> {
    w.count(sets.len())?;
    for set in sets {
        w.count(set.len())?;
        for &(id, chance) in set {
            w.rawcode(id);
            w.u32(chance);
        }
    }
    Ok(())
}

fn read_sets(r: &mut Reader) -> BinResult<Vec<ItemSet>> {
    r.list(4, |r| r.list(8, |r| Ok((r.rawcode()?, r.u32()?))))
}

/// The versions read and written: Reign of Chaos, The Frozen Throne,
/// Reforged 2.0.
pub const VERSIONS: [u32; 3] = [7, 8, 13];

fn header(r: &mut Reader) -> BinResult<(u32, u32)> {
    if r.array::<4>()? != MAGIC {
        return Err(BinError::new(0, "not a placement file: it doesn't start with W3do"));
    }
    let version = r.u32()?;
    if !VERSIONS.contains(&version) {
        return Err(BinError::new(4, format!("unknown doo version {version} (7, 8 and 13 are known)")));
    }
    Ok((version, r.u32()?))
}

impl Doodads {
    /// The file's bytes, in its layout.
    pub fn to_bytes(&self) -> BinResult<Vec<u8>> {
        let mut w = Writer::new();
        w.bytes(&MAGIC);
        w.u32(self.version);
        w.u32(self.subversion);
        w.count(self.doodads.len())?;
        let v13 = self.version >= 13;
        for d in &self.doodads {
            write_placement(&mut w, &d.placement, self.layout);
            if v13 {
                w.u32(d.reforged.group);
            }
            w.u8(d.flags);
            w.u8(d.life);
            if self.version >= 8 {
                w.i32(d.item_table);
                write_sets(&mut w, &d.item_sets)?;
            }
            if v13 {
                w.u32(d.reforged.unknown);
            }
            w.i32(d.number);
            if v13 {
                write_reforged_tail(&mut w, &d.reforged)?;
            }
        }
        w.u32(self.special_version);
        w.count(self.specials.len())?;
        for s in &self.specials {
            w.rawcode(s.id);
            w.u32(s.variation);
            w.u32(s.x);
            w.u32(s.y);
        }
        Ok(w.into_bytes())
    }
}

impl Units {
    /// The file's bytes, in its layout.
    pub fn to_bytes(&self) -> BinResult<Vec<u8>> {
        let mut w = Writer::new();
        w.bytes(&MAGIC);
        w.u32(self.version);
        w.u32(self.subversion);
        w.count(self.units.len())?;
        let tft = self.subversion >= 11;
        let v13 = self.version >= 13;
        for u in &self.units {
            write_placement(&mut w, &u.placement, self.layout);
            if v13 {
                w.u32(u.reforged.group);
            }
            w.u8(u.flags);
            w.u32(u.player & 0xFFFF | u32::from(u.uprooted) << 16);
            w.bytes(&u.unknown);
            w.i32(u.hp);
            w.i32(u.mana);
            if tft {
                w.i32(u.item_table);
            }
            write_sets(&mut w, &u.item_sets)?;
            w.u32(u.gold);
            w.f32(u.target_acquisition);
            w.u32(u.level);
            if tft {
                for s in u.stats {
                    w.u32(s);
                }
            }
            w.count(u.items.len())?;
            for &(slot, id) in &u.items {
                w.u32(slot);
                w.rawcode(id);
            }
            w.count(u.abilities.len())?;
            for &(id, autocast, level) in &u.abilities {
                w.rawcode(id);
                w.u32(autocast);
                w.u32(level);
            }
            match &u.random {
                Random::Any { level, class } => {
                    w.u32(0);
                    w.bytes(&level.to_le_bytes()[..3]);
                    w.u8(*class);
                }
                Random::Group { group, position } => {
                    w.u32(1);
                    w.u32(*group);
                    w.u32(*position);
                }
                Random::Table(choices) => {
                    w.u32(2);
                    w.count(choices.len())?;
                    for &(id, chance) in choices {
                        w.rawcode(id);
                        w.u32(chance);
                    }
                }
                Random::None(n) => w.u32(*n),
            }
            w.i32(u.color);
            w.i32(u.waygate);
            w.i32(u.number);
            if v13 {
                write_reforged_tail(&mut w, &u.reforged)?;
            }
        }
        Ok(w.into_bytes())
    }
}

/// The smallest a placement can be.
fn placement_size(layout: Layout) -> usize {
    if layout == Layout::Skins { 40 } else { 36 }
}

/// Reads a `war3map.doo` in `layout`. Every byte must be read.
pub fn parse_doodads(bytes: &[u8], layout: Layout) -> BinResult<Doodads> {
    let mut r = Reader::new(bytes);
    let (version, subversion) = header(&mut r)?;
    let v13 = version >= 13;
    let doodads = r.list(placement_size(layout) + 6, |r| {
        let placement = read_placement(r, layout)?;
        let mut reforged = Reforged::default();
        if v13 {
            reforged.group = r.u32()?;
        }
        let flags = r.u8()?;
        let life = r.u8()?;
        let (item_table, item_sets) = if version >= 8 { (r.i32()?, read_sets(r)?) } else { (-1, Vec::new()) };
        if v13 {
            reforged.unknown = r.u32()?;
        }
        let number = r.i32()?;
        if v13 {
            read_reforged_tail(r, &mut reforged)?;
        }
        Ok(Doodad { placement, flags, life, item_table, item_sets, number, reforged })
    })?;
    let special_version = r.u32()?;
    let specials = r.list(16, |r| {
        Ok(Special { id: r.rawcode()?, variation: r.u32()?, x: r.u32()?, y: r.u32()? })
    })?;
    r.finish()?;
    Ok(Doodads { version, subversion, layout, doodads, special_version, specials })
}

/// Reads a `war3mapUnits.doo` in `layout`. Every byte must be read.
pub fn parse_units(bytes: &[u8], layout: Layout) -> BinResult<Units> {
    let mut r = Reader::new(bytes);
    let (version, subversion) = header(&mut r)?;
    let tft = subversion >= 11;
    let v13 = version >= 13;
    let units = r.list(placement_size(layout) + 40, |r| {
        let placement = read_placement(r, layout)?;
        let mut reforged = Reforged::default();
        if v13 {
            reforged.group = r.u32()?;
        }
        let flags = r.u8()?;
        let owner = r.u32()?;
        let (player, uprooted) = (owner & 0xFFFF, (owner >> 16) as u16);
        let unknown = r.array()?;
        let hp = r.i32()?;
        let mana = r.i32()?;
        let item_table = if tft { r.i32()? } else { -1 };
        let item_sets = read_sets(r)?;
        let gold = r.u32()?;
        let target_acquisition = r.f32()?;
        let level = r.u32()?;
        let stats = if tft { [r.u32()?, r.u32()?, r.u32()?] } else { [0; 3] };
        let items = r.list(8, |r| Ok((r.u32()?, r.rawcode()?)))?;
        let abilities = r.list(12, |r| Ok((r.rawcode()?, r.u32()?, r.u32()?)))?;
        let random = match r.u32()? {
            0 => {
                let [a, b, c, class] = r.array()?;
                // 24 bits, signed: 0xFFFFFF is -1, any level.
                let level = i32::from_le_bytes([a, b, c, if c & 0x80 != 0 { 0xFF } else { 0 }]);
                Random::Any { level, class }
            }
            1 => Random::Group { group: r.u32()?, position: r.u32()? },
            2 => Random::Table(r.list(8, |r| Ok((r.rawcode()?, r.u32()?)))?),
            n => Random::None(n),
        };
        let (color, waygate, number) = (r.i32()?, r.i32()?, r.i32()?);
        if v13 {
            read_reforged_tail(r, &mut reforged)?;
        }
        Ok(Unit {
            placement,
            flags,
            player,
            uprooted,
            unknown,
            hp,
            mana,
            item_table,
            item_sets,
            gold,
            target_acquisition,
            level,
            stats,
            items,
            abilities,
            random,
            color,
            waygate,
            number,
            reforged,
        })
    })?;
    r.finish()?;
    Ok(Units { version, subversion, layout, units })
}

/// Reads a `war3map.doo` whose layout isn't known (no `war3map.w3i`):
/// the older one first, then 1.32's.
pub fn parse_doodads_any(bytes: &[u8]) -> BinResult<Doodads> {
    parse_doodads(bytes, Layout::Classic).or_else(|e| parse_doodads(bytes, Layout::Skins).map_err(|_| e))
}

/// Reads a `war3mapUnits.doo` whose layout isn't known.
pub fn parse_units_any(bytes: &[u8]) -> BinResult<Units> {
    parse_units(bytes, Layout::Classic).or_else(|e| parse_units(bytes, Layout::Skins).map_err(|_| e))
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
