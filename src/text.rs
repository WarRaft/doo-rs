//! The text forms of the two files: BNI, a header section (`[doodads]`
//! or `[units]`: the file's versions), then a section per thing placed,
//! in file order.
//!
//! ```ini
//! [doodads]
//! version=8
//! subversion=11
//! special_version=0
//!
//! [doodad]
//! id=LTlt
//! variation=2
//! x=-1024
//! y=512.5
//! z=0
//! angle=4.712389
//! scale=1,1,1
//! flags=2
//! life=100
//! item_table=-1
//! number=0
//!
//! [special]
//! id=ZTx2
//! variation=0
//! x=12
//! y=40
//! ```
//!
//! ```ini
//! [units]
//! version=8
//! subversion=11
//!
//! [unit]
//! id=hfoo
//! ...
//! player=0
//! hp=-1
//! mana=-1
//! item_table=-1
//! set=50,ratf,50,rde1
//! gold=12500
//! target_acquisition=-1
//! level=1
//! stats=0,0,0
//! item=0,ratf
//! ability=AHbz,0,2
//! random=any,0,0
//! color=-1
//! waygate=-1
//! number=12
//! ```
//!
//! - `uprooted=1` after `player`: an Ancient that starts uprooted; not
//!   written when it doesn't.
//! - `skin` only in the layout that has it (1.32: [`Layout::Skins`]);
//!   `item_table` and `set` only where the versions have them.
//! - `set=chance,id,...`: one set of items dropped, one of them by its
//!   chance (the file stores the id first); `item=slot,id`;
//!   `ability=id,autocast,level`; `stats=strength,agility,intelligence`.
//! - `random=any,level,class`, `random=group,group,position`,
//!   `random=table` with a `choice=chance,id` line per choice, or
//!   `random=none,value` for the value a unit that isn't random keeps.
//! - Ids are their four characters, or `0x` and hex; numbers the shortest
//!   decimal that reads back as the same `f32`, a NaN as `0x` and its bits.
//! - A field left out takes World Editor's default ([`Unit::new`]).

use bni_rs::Document;
use bni_rs::ast::{Field, Item, Section};
use parser_rs::{ParseError, Span};

use crate::{Doodad, Doodads, FileKind, ItemSet, Layout, Light, Placement, Random, Rawcode, Reforged, Special, Unit, Units};

/// The header sections.
pub const DOODADS: &str = "doodads";
pub const UNITS: &str = "units";

// ---------------------------------------------------------------- writing

fn real(v: f32) -> String {
    if v.is_nan() { format!("0x{:08X}", v.to_bits()) } else { v.to_string() }
}

/// An id: its four characters when they are letters, digits or `_`, else
/// `0x` and hex.
fn code(c: Rawcode) -> String {
    if c.0.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_') {
        c.to_string()
    } else {
        format!("0x{:08X}", c.to_int())
    }
}

fn placement(out: &mut String, p: &Placement, layout: Layout) {
    *out += &format!("id={}\nvariation={}\n", code(p.id), p.variation);
    *out += &format!("x={}\ny={}\nz={}\nangle={}\n", real(p.x), real(p.y), real(p.z), real(p.angle));
    *out += &format!("scale={},{},{}\n", real(p.scale[0]), real(p.scale[1]), real(p.scale[2]));
    if layout == Layout::Skins {
        *out += &format!("skin={}\n", code(p.skin));
    }
}

/// Version 13's: `group` (after the placement), then (after `number`)
/// `roll`, `pitch`, a `light=` line per light.
fn reforged_head(out: &mut String, r: &Reforged) {
    *out += &format!("group={}\n", r.group);
}

fn reforged_tail(out: &mut String, r: &Reforged) {
    *out += &format!("roll={}\npitch={}\n", real(r.roll), real(r.pitch));
    for l in &r.lights {
        let c = l.color;
        *out += &format!(
            "light={},{},{},{},{},{},{},{},{},{},{},{}\n",
            l.index,
            l.shadows,
            c[0],
            c[1],
            c[2],
            c[3],
            real(l.intensity),
            real(l.shadow_start),
            real(l.shadow_end),
            real(l.quadratic),
            real(l.linear),
            real(l.damping)
        );
    }
}

fn sets(out: &mut String, sets: &[ItemSet]) {
    for set in sets {
        let pairs: Vec<String> = set.iter().map(|&(id, chance)| format!("{chance},{}", code(id))).collect();
        *out += &format!("set={}\n", pairs.join(","));
    }
}

/// The text form of a `war3map.doo`.
pub fn doodads_to_text(f: &Doodads) -> String {
    let mut out = format!(
        "[{DOODADS}]\nversion={}\nsubversion={}\nspecial_version={}\n",
        f.version, f.subversion, f.special_version
    );
    let v13 = f.version >= 13;
    for d in &f.doodads {
        out += "\n[doodad]\n";
        placement(&mut out, &d.placement, f.layout);
        if v13 {
            reforged_head(&mut out, &d.reforged);
        }
        out += &format!("flags={}\nlife={}\n", d.flags, d.life);
        if f.version >= 8 {
            out += &format!("item_table={}\n", d.item_table);
            sets(&mut out, &d.item_sets);
        }
        if v13 {
            out += &format!("unknown13={}\n", d.reforged.unknown);
        }
        out += &format!("number={}\n", d.number);
        if v13 {
            reforged_tail(&mut out, &d.reforged);
        }
    }
    for s in &f.specials {
        out += &format!("\n[special]\nid={}\nvariation={}\nx={}\ny={}\n", code(s.id), s.variation, s.x, s.y);
    }
    out
}

/// The text form of a `war3mapUnits.doo`.
pub fn units_to_text(f: &Units) -> String {
    let tft = f.subversion >= 11;
    let mut out = format!("[{UNITS}]\nversion={}\nsubversion={}\n", f.version, f.subversion);
    let v13 = f.version >= 13;
    for u in &f.units {
        out += "\n[unit]\n";
        placement(&mut out, &u.placement, f.layout);
        if v13 {
            reforged_head(&mut out, &u.reforged);
        }
        out += &format!("flags={}\nplayer={}\n", u.flags, u.player);
        if u.uprooted != 0 {
            out += &format!("uprooted={}\n", u.uprooted);
        }
        out += &format!("unknown={},{}\n", u.unknown[0], u.unknown[1]);
        out += &format!("hp={}\nmana={}\n", u.hp, u.mana);
        if tft {
            out += &format!("item_table={}\n", u.item_table);
        }
        sets(&mut out, &u.item_sets);
        out += &format!("gold={}\ntarget_acquisition={}\nlevel={}\n", u.gold, real(u.target_acquisition), u.level);
        if tft {
            out += &format!("stats={},{},{}\n", u.stats[0], u.stats[1], u.stats[2]);
        }
        for &(slot, id) in &u.items {
            out += &format!("item={slot},{}\n", code(id));
        }
        for &(id, autocast, level) in &u.abilities {
            out += &format!("ability={},{autocast},{level}\n", code(id));
        }
        match &u.random {
            Random::Any { level, class } => out += &format!("random=any,{level},{class}\n"),
            Random::Group { group, position } => out += &format!("random=group,{group},{position}\n"),
            Random::Table(choices) => {
                out += "random=table\n";
                for &(id, chance) in choices {
                    out += &format!("choice={chance},{}\n", code(id));
                }
            }
            Random::None(n) => out += &format!("random=none,{}\n", *n as i32),
        }
        out += &format!("color={}\nwaygate={}\nnumber={}\n", u.color, u.waygate, u.number);
        if v13 {
            reforged_tail(&mut out, &u.reforged);
        }
    }
    out
}

/// The text form of the file named `name` (which of the two it is),
/// read from `bytes` in `layout`.
pub fn to_text(name: &str, bytes: &[u8], layout: Layout) -> crate::BinResult<String> {
    Ok(match FileKind::of(name) {
        FileKind::Doodads => doodads_to_text(&crate::parse_doodads(bytes, layout)?),
        FileKind::Units => units_to_text(&crate::parse_units(bytes, layout)?),
    })
}

// ---------------------------------------------------------------- reading

/// Is `doc` the text form of one of the two files?
pub fn is_placement_text(doc: &Document) -> bool {
    doc.sections.first().is_some_and(|s| s.name.text == DOODADS || s.name.text == UNITS)
}

/// What a reader read: the file when the text has no errors, and every
/// error, in line order.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed<T> {
    pub file: Option<T>,
    pub errors: Vec<ParseError>,
}

struct Errors(Vec<ParseError>);

impl Errors {
    fn at(&mut self, span: Span, message: impl Into<String>) {
        self.0.push(error(span, message));
    }
    fn finish<T>(mut self, file: T) -> Parsed<T> {
        self.0.sort_by_key(|e| (e.line, e.col));
        let file = self.0.is_empty().then_some(file);
        Parsed { file, errors: self.0 }
    }
}

/// A section's items by key: one each, or all of a repeated one; what's
/// left at the end is an error.
struct Fields<'a> {
    section: &'a str,
    items: Vec<(&'a str, &'a Item)>,
    used: Vec<bool>,
    known: &'static [&'static str],
}

impl<'a> Fields<'a> {
    fn new(section: &'a Section, known: &'static [&'static str], e: &mut Errors) -> Fields<'a> {
        let mut items = Vec::new();
        for item in &section.items {
            match &item.key {
                Some(k) => items.push((k.text.trim(), item)),
                None => e.at(item_span(item), "a field without a name"),
            }
        }
        let used = vec![false; items.len()];
        Fields { section: &section.name.text, items, used, known }
    }

    fn all(&mut self, key: &str) -> Vec<&'a Item> {
        let mut out = Vec::new();
        for (n, (k, item)) in self.items.iter().enumerate() {
            if *k == key {
                self.used[n] = true;
                out.push(*item);
            }
        }
        out
    }

    fn one(&mut self, key: &str, e: &mut Errors) -> Option<&'a Item> {
        let all = self.all(key);
        for item in all.iter().skip(1) {
            e.at(item_span(item), format!("`{key}` is set twice"));
        }
        all.first().copied()
    }

    /// Reads `key` with `read` into `out`, when it's there.
    fn get<T>(&mut self, key: &str, out: &mut T, e: &mut Errors, read: impl Fn(&[Field]) -> Result<T, String>) {
        if let Some(item) = self.one(key, e) {
            match read(&item.fields) {
                Ok(v) => *out = v,
                Err(m) => e.at(item_span(item), format!("`{key}`: {m}")),
            }
        }
    }

    /// A key the version or layout doesn't have: an error when it's there.
    fn absent(&mut self, key: &str, why: &str, e: &mut Errors) {
        for item in self.all(key) {
            e.at(item_span(item), format!("`{key}` is {why}"));
        }
    }

    fn finish(self, e: &mut Errors) {
        for (n, (k, item)) in self.items.iter().enumerate() {
            if !self.used[n] {
                e.at(item_span(item), format!("no field `{k}` in [{}]: it has {}", self.section, self.known.join(", ")));
            }
        }
    }
}

fn one(fields: &[Field]) -> Result<String, String> {
    match fields {
        [f] => Ok(f.text().trim().to_string()),
        _ => Err("one value".into()),
    }
}

fn int<T: std::str::FromStr>(fields: &[Field]) -> Result<T, String> {
    one(fields)?.parse().map_err(|_| "a whole number in range".into())
}

fn float_text(t: &str) -> Result<f32, String> {
    match t.strip_prefix("0x") {
        Some(h) => u32::from_str_radix(h, 16).map(f32::from_bits).ok(),
        None => t.parse().ok(),
    }
    .ok_or_else(|| "a number".into())
}

fn float(fields: &[Field]) -> Result<f32, String> {
    float_text(&one(fields)?)
}

fn id_text(t: &str) -> Result<Rawcode, String> {
    Rawcode::parse(t).ok_or_else(|| format!("`{t}` isn't an id: four characters, or 0x and eight hex digits"))
}

fn id(fields: &[Field]) -> Result<Rawcode, String> {
    id_text(&one(fields)?)
}

/// The fields' texts, trimmed.
fn texts(fields: &[Field]) -> Vec<String> {
    fields.iter().map(|f| f.text().trim().to_string()).collect()
}

fn header(section: &Section, keys: &'static [&'static str], e: &mut Errors) -> (u32, u32, u32) {
    let mut f = Fields::new(section, keys, e);
    let (mut version, mut subversion, mut special) = (8, 11, 0);
    f.get("version", &mut version, e, |v| match int::<u32>(v)? {
        n @ (7 | 8 | 13) => Ok(n),
        n => Err(format!("{n}: 7 (Reign of Chaos), 8 (The Frozen Throne) or 13 (Reforged 2.0)")),
    });
    f.get("subversion", &mut subversion, e, int);
    if keys.contains(&"special_version") {
        f.get("special_version", &mut special, e, int);
    }
    f.finish(e);
    (version, subversion, special)
}

fn read_placement(f: &mut Fields, layout: Layout, e: &mut Errors) -> Placement {
    let mut p = Placement::new(Rawcode::NONE, 0.0, 0.0);
    f.get("id", &mut p.id, e, id);
    f.get("variation", &mut p.variation, e, int);
    f.get("x", &mut p.x, e, float);
    f.get("y", &mut p.y, e, float);
    f.get("z", &mut p.z, e, float);
    f.get("angle", &mut p.angle, e, float);
    f.get("scale", &mut p.scale, e, |v| {
        let t = texts(v);
        let [a, b, c] = t.as_slice() else { return Err("x, y, z: three numbers".into()) };
        Ok([float_text(a)?, float_text(b)?, float_text(c)?])
    });
    if layout == Layout::Skins {
        f.get("skin", &mut p.skin, e, id);
    } else {
        f.absent("skin", "only in maps for 1.32 and later (war3map.w3i version 31 and up)", e);
    }
    p
}

/// Version 13's fields into `r` (`doodad`: its `unknown13` too); in an
/// older file, errors where they are.
fn read_reforged(f: &mut Fields, version: u32, doodad: bool, r: &mut Reforged, e: &mut Errors) {
    let why = "in version 13 (Reforged 2.0) and later";
    if version < 13 {
        for key in ["group", "roll", "pitch", "light", "unknown13"] {
            f.absent(key, why, e);
        }
        return;
    }
    f.get("group", &mut r.group, e, int);
    if doodad {
        f.get("unknown13", &mut r.unknown, e, int);
    } else {
        f.absent("unknown13", "a doodad's", e);
    }
    f.get("roll", &mut r.roll, e, float);
    f.get("pitch", &mut r.pitch, e, float);
    for item in f.all("light") {
        let t = texts(&item.fields);
        let light = (|| -> Result<Light, String> {
            let [index, shadows, c0, c1, c2, c3, intensity, start, end, quadratic, linear, damping] = t.as_slice() else {
                return Err("index, shadows, the colour's four bytes, intensity, shadows' start and end, quadratic, linear, damping".into());
            };
            let n = |s: &String| s.parse::<u32>().map_err(|_| "whole numbers".to_string());
            let b = |s: &String| s.parse::<u8>().map_err(|_| "colour bytes 0 to 255".to_string());
            Ok(Light {
                index: n(index)?,
                shadows: n(shadows)?,
                color: [b(c0)?, b(c1)?, b(c2)?, b(c3)?],
                intensity: float_text(intensity)?,
                shadow_start: float_text(start)?,
                shadow_end: float_text(end)?,
                quadratic: float_text(quadratic)?,
                linear: float_text(linear)?,
                damping: float_text(damping)?,
            })
        })();
        match light {
            Ok(l) => r.lights.push(l),
            Err(m) => e.at(item_span(item), format!("`light`: {m}")),
        }
    }
}

/// `set=chance,id,...`, every one.
fn read_sets(f: &mut Fields, e: &mut Errors) -> Vec<ItemSet> {
    let mut out = Vec::new();
    for item in f.all("set") {
        match pairs(&item.fields) {
            Ok(set) => out.push(set),
            Err(m) => e.at(item_span(item), format!("`set`: {m}")),
        }
    }
    out
}

/// `chance,id,chance,id,...` as (id, chance) pairs; nothing for an empty
/// value.
fn pairs(fields: &[Field]) -> Result<Vec<(Rawcode, u32)>, String> {
    let t = texts(fields);
    if t.is_empty() || (t.len() == 1 && t[0].is_empty()) {
        return Ok(Vec::new());
    }
    if !t.len().is_multiple_of(2) {
        return Err("pairs: a chance, then an id".into());
    }
    t.chunks(2)
        .map(|p| Ok((id_text(&p[1])?, p[0].parse().map_err(|_| "a chance is a whole number")?)))
        .collect()
}

/// Reads a `war3map.doo`'s text form, in `layout`.
pub fn doodads_from_text(text: &str, layout: Layout) -> Parsed<Doodads> {
    let doc = bni_rs::parse_text(text);
    let mut e = Errors(doc.errors.clone());
    let mut file = Doodads { version: 8, subversion: 11, layout, doodads: Vec::new(), special_version: 0, specials: Vec::new() };
    let Some((head, rest)) = doc.sections.split_first().filter(|(h, _)| h.name.text == DOODADS) else {
        e.at(first_span(&doc), format!("the file starts with [{DOODADS}]"));
        return e.finish(file);
    };
    (file.version, file.subversion, file.special_version) =
        header(head, &["version", "subversion", "special_version"], &mut e);
    const DOODAD: [&str; 18] = [
        "id", "variation", "x", "y", "z", "angle", "scale", "skin", "group", "flags", "life", "item_table", "set", "unknown13", "number",
        "roll", "pitch", "light",
    ];
    for section in rest {
        match section.name.text.as_str() {
            "doodad" => {
                let mut f = Fields::new(section, &DOODAD, &mut e);
                let placement = read_placement(&mut f, layout, &mut e);
                let mut d = Doodad { placement, flags: 2, life: 100, item_table: -1, item_sets: Vec::new(), number: 0, reforged: Reforged::default() };
                read_reforged(&mut f, file.version, true, &mut d.reforged, &mut e);
                f.get("flags", &mut d.flags, &mut e, int);
                f.get("life", &mut d.life, &mut e, int);
                if file.version >= 8 {
                    f.get("item_table", &mut d.item_table, &mut e, int);
                    d.item_sets = read_sets(&mut f, &mut e);
                } else {
                    f.absent("item_table", "in version 8 (The Frozen Throne) and later", &mut e);
                    f.absent("set", "in version 8 (The Frozen Throne) and later", &mut e);
                }
                f.get("number", &mut d.number, &mut e, int);
                f.finish(&mut e);
                file.doodads.push(d);
            }
            "special" => {
                let mut f = Fields::new(section, &["id", "variation", "x", "y"], &mut e);
                let mut s = Special { id: Rawcode::NONE, variation: 0, x: 0, y: 0 };
                f.get("id", &mut s.id, &mut e, id);
                f.get("variation", &mut s.variation, &mut e, int);
                f.get("x", &mut s.x, &mut e, int);
                f.get("y", &mut s.y, &mut e, int);
                f.finish(&mut e);
                file.specials.push(s);
            }
            other => e.at(section.name.span, format!("no section [{other}]: after [{DOODADS}] come [doodad] and [special]")),
        }
    }
    e.finish(file)
}

/// Reads a `war3mapUnits.doo`'s text form, in `layout`.
pub fn units_from_text(text: &str, layout: Layout) -> Parsed<Units> {
    let doc = bni_rs::parse_text(text);
    let mut e = Errors(doc.errors.clone());
    let mut file = Units { version: 8, subversion: 11, layout, units: Vec::new() };
    let Some((head, rest)) = doc.sections.split_first().filter(|(h, _)| h.name.text == UNITS) else {
        e.at(first_span(&doc), format!("the file starts with [{UNITS}]"));
        return e.finish(file);
    };
    (file.version, file.subversion, _) = header(head, &["version", "subversion"], &mut e);
    let tft = file.subversion >= 11;
    const UNIT: [&str; 32] = [
        "id", "variation", "x", "y", "z", "angle", "scale", "skin", "group", "flags", "player", "uprooted", "unknown", "hp", "mana",
        "item_table", "set", "gold", "target_acquisition", "level", "stats", "item", "ability", "random", "choice",
        "color", "waygate", "number", "roll", "pitch", "light", "unknown13",
    ];
    for section in rest {
        if section.name.text != "unit" {
            e.at(section.name.span, format!("no section [{}]: after [{UNITS}] every section is [unit]", section.name.text));
            continue;
        }
        let mut f = Fields::new(section, &UNIT, &mut e);
        let mut u = Unit::new(Rawcode::NONE, 0.0, 0.0, 0);
        u.placement = read_placement(&mut f, layout, &mut e);
        read_reforged(&mut f, file.version, false, &mut u.reforged, &mut e);
        f.get("flags", &mut u.flags, &mut e, int);
        f.get("player", &mut u.player, &mut e, int);
        f.get("uprooted", &mut u.uprooted, &mut e, int);
        f.get("unknown", &mut u.unknown, &mut e, |v| {
            let t = texts(v);
            let [a, b] = t.as_slice() else { return Err("two bytes".into()) };
            let byte = |s: &String| s.parse::<u8>().map_err(|_| "numbers from 0 to 255".to_string());
            Ok([byte(a)?, byte(b)?])
        });
        f.get("hp", &mut u.hp, &mut e, int);
        f.get("mana", &mut u.mana, &mut e, int);
        if tft {
            f.get("item_table", &mut u.item_table, &mut e, int);
        } else {
            f.absent("item_table", "in subversion 11 (The Frozen Throne)", &mut e);
        }
        u.item_sets = read_sets(&mut f, &mut e);
        f.get("gold", &mut u.gold, &mut e, int);
        f.get("target_acquisition", &mut u.target_acquisition, &mut e, float);
        f.get("level", &mut u.level, &mut e, int);
        if tft {
            f.get("stats", &mut u.stats, &mut e, |v| {
                let t = texts(v);
                let [a, b, c] = t.as_slice() else { return Err("strength, agility, intelligence".into()) };
                let n = |s: &String| s.parse::<u32>().map_err(|_| "whole numbers".to_string());
                Ok([n(a)?, n(b)?, n(c)?])
            });
        } else {
            f.absent("stats", "in subversion 11 (The Frozen Throne)", &mut e);
        }
        for item in f.all("item") {
            let t = texts(&item.fields);
            match t.as_slice() {
                [slot, c] => match (slot.parse(), id_text(c)) {
                    (Ok(slot), Ok(c)) => u.items.push((slot, c)),
                    (_, Err(m)) => e.at(item_span(item), format!("`item`: {m}")),
                    _ => e.at(item_span(item), "`item`: the slot is a whole number"),
                },
                _ => e.at(item_span(item), "`item=slot,id`"),
            }
        }
        for item in f.all("ability") {
            let t = texts(&item.fields);
            match t.as_slice() {
                [c, auto, level] => match (id_text(c), auto.parse(), level.parse()) {
                    (Ok(c), Ok(auto), Ok(level)) => u.abilities.push((c, auto, level)),
                    (Err(m), _, _) => e.at(item_span(item), format!("`ability`: {m}")),
                    _ => e.at(item_span(item), "`ability`: autocast and level are whole numbers"),
                },
                _ => e.at(item_span(item), "`ability=id,autocast,level`"),
            }
        }
        let choices = f.all("choice");
        if let Some(item) = f.one("random", &mut e) {
            let t = texts(&item.fields);
            let n = |s: &String| s.parse::<i64>().map_err(|_| "whole numbers".to_string());
            let random = match t.first().map(String::as_str) {
                Some("any") if t.len() == 3 => n(&t[1]).and_then(|level| {
                    Ok(Random::Any { level: level as i32, class: t[2].parse().map_err(|_| "the class is 0 to 255")? })
                }),
                Some("group") if t.len() == 3 => {
                    n(&t[1]).and_then(|g| n(&t[2]).map(|p| Random::Group { group: g as u32, position: p as u32 }))
                }
                Some("table") if t.len() == 1 => {
                    let mut list = Vec::new();
                    for c in &choices {
                        match pairs(&c.fields) {
                            Ok(p) => list.extend(p),
                            Err(m) => e.at(item_span(c), format!("`choice`: {m}")),
                        }
                    }
                    Ok(Random::Table(list))
                }
                Some("none") if t.len() == 2 => n(&t[1]).map(|v| Random::None(v as u32)),
                _ => Err("`random=any,level,class`, `random=group,group,position`, `random=table` or `random=none,value`".into()),
            };
            match random {
                Ok(r) => u.random = r,
                Err(m) => e.at(item_span(item), m),
            }
        }
        if !matches!(u.random, Random::Table(_)) {
            for c in choices {
                e.at(item_span(c), "`choice` lines go with `random=table`");
            }
        }
        f.get("color", &mut u.color, &mut e, int);
        f.get("waygate", &mut u.waygate, &mut e, int);
        f.get("number", &mut u.number, &mut e, int);
        f.finish(&mut e);
        file.units.push(u);
    }
    e.finish(file)
}

/// The bytes of the text form `text` of the file named `name`, in
/// `layout`; the errors, in line order, when it has some.
pub fn from_text(name: &str, text: &str, layout: Layout) -> Result<Vec<u8>, Vec<ParseError>> {
    let bytes = match FileKind::of(name) {
        FileKind::Doodads => {
            let p = doodads_from_text(text, layout);
            p.file.map(|f| f.to_bytes()).ok_or(p.errors)?
        }
        FileKind::Units => {
            let p = units_from_text(text, layout);
            p.file.map(|f| f.to_bytes()).ok_or(p.errors)?
        }
    };
    bytes.map_err(|err| vec![error(Span::new(1, 1, 1, 2), err.to_string())])
}

/// What would stop the text form `text` of the file named `name` from
/// saving.
pub fn errors(name: &str, text: &str, layout: Layout) -> Vec<ParseError> {
    from_text(name, text, layout).err().unwrap_or_default()
}

fn first_span(doc: &Document) -> Span {
    doc.sections.first().map_or(Span::new(0, 0, 0, 1), |s| s.name.span)
}

fn error(span: Span, message: impl Into<String>) -> ParseError {
    let end_col = if span.end_line == span.start_line { span.end_col.max(span.start_col + 1) } else { span.start_col + 1 };
    ParseError { message: message.into(), line: span.start_line, col: span.start_col, end_col }
}

fn item_span(item: &Item) -> Span {
    let start = item.key.as_ref().map_or(item.eq, |k| k.span);
    let end = item.fields.last().map_or(item.eq, |f| f.span);
    Span::new(start.start_line, start.start_col, end.end_line, end.end_col)
}

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
