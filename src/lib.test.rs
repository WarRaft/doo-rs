use super::*;

/// Every map's placements read and write back: `DOO_CORPUS` is a folder
/// of `<map>/war3map.doo`, `war3mapUnits.doo` and `war3map.w3i`.
#[test]
#[ignore]
fn corpus() {
    let dir = std::env::var("DOO_CORPUS").expect("DOO_CORPUS");
    let (mut n, mut doodads, mut units, mut bad) = (0, 0, 0, Vec::new());
    for entry in std::fs::read_dir(dir).unwrap() {
        let folder = entry.unwrap().path();
        let layout = std::fs::read(folder.join("war3map.w3i")).ok().as_deref().and_then(Layout::from_w3i).unwrap_or_default();
        if let Ok(bytes) = std::fs::read(folder.join("war3map.doo")) {
            n += 1;
            match parse_doodads(&bytes, layout) {
                Ok(f) if f.to_bytes().unwrap() == bytes => {
                    doodads += f.doodads.len();
                    if text::from_text("war3map.doo", &text::doodads_to_text(&f), layout).ok() != Some(bytes.clone()) {
                        bad.push(format!("{}: doo differs through text", folder.display()));
                    }
                }
                Ok(_) => bad.push(format!("{}: doo differs", folder.display())),
                Err(e) => bad.push(format!("{}: doo {e}", folder.display())),
            }
        }
        if let Ok(bytes) = std::fs::read(folder.join("war3mapUnits.doo")) {
            match parse_units(&bytes, layout) {
                Ok(f) if f.to_bytes().unwrap() == bytes => {
                    units += f.units.len();
                    if text::from_text("war3mapUnits.doo", &text::units_to_text(&f), layout).ok() != Some(bytes.clone()) {
                        bad.push(format!("{}: units differ through text", folder.display()));
                    }
                }
                Ok(_) => bad.push(format!("{}: units differ", folder.display())),
                Err(e) => bad.push(format!("{}: units {e}", folder.display())),
            }
        }
    }
    println!("{n} maps, {doodads} doodads, {units} units");
    assert!(bad.is_empty(), "{} bad:\n{}", bad.len(), bad.join("\n"));
}


pub(crate) fn doodads(layout: Layout) -> Doodads {
    let mut p = Placement::new(Rawcode(*b"LTlt"), -1024.0, 512.5);
    p.variation = 2;
    p.angle = 4.712389;
    if layout == Layout::Skins {
        p.skin = Rawcode(*b"LTl2");
    }
    Doodads {
        version: 8,
        subversion: 11,
        layout,
        doodads: vec![
            Doodad { placement: p, flags: 2, life: 100, item_table: -1, item_sets: vec![], number: 0, reforged: Reforged::default() },
            Doodad { placement: Placement { z: f32::from_bits(0x7FC0_0001), ..p }, flags: 0, life: 50, item_table: 3, item_sets: vec![vec![(Rawcode(*b"ratf"), 50), (Rawcode::NONE, 50)], vec![]], number: 1, reforged: Reforged::default() },
        ],
        special_version: 0,
        specials: vec![Special { id: Rawcode(*b"ZTx2"), variation: 0, x: 12, y: 40 }],
    }
}

pub(crate) fn units(layout: Layout) -> Units {
    let mut hero = Unit::new(Rawcode(*b"Hpal"), 128.0, -64.0, 1);
    hero.stats = [20, 15, 18];
    hero.level = 3;
    hero.items = vec![(0, Rawcode(*b"ratf"))];
    hero.abilities = vec![(Rawcode(*b"AHhb"), 1, 2)];
    hero.item_sets = vec![vec![(Rawcode(*b"rde1"), 100)]];
    hero.number = 7;
    let mut random = Unit::new(Rawcode(*b"uDNR"), 0.0, 0.0, 0);
    random.random = Random::Table(vec![(Rawcode(*b"YYU/"), 60), (Rawcode(*b"hfoo"), 40)]);
    let mut group = Unit::new(Rawcode(*b"iDNR"), 1.0, 1.0, 15);
    group.random = Random::Group { group: 1, position: 2 };
    let mut plain = Unit::new(Rawcode(*b"ngol"), 2.0, 2.0, 15);
    plain.random = Random::None(641);
    let mut any = Unit::new(Rawcode(*b"nfoo"), 3.0, 3.0, 12);
    any.random = Random::Any { level: -1, class: 3 };
    if layout == Layout::Skins {
        hero.placement.skin = Rawcode(*b"Hpal");
    }
    Units { version: 8, subversion: 11, layout, units: vec![hero, random, group, plain, any] }
}

#[test]
fn reads_and_writes_back_both_files_both_layouts() {
    for layout in [Layout::Classic, Layout::Skins] {
        let d = doodads(layout);
        let bytes = d.to_bytes().unwrap();
        assert_eq!(parse_doodads(&bytes, layout).unwrap(), d);
        let u = units(layout);
        let bytes = u.to_bytes().unwrap();
        assert_eq!(parse_units(&bytes, layout).unwrap(), u);
    }
    // Reign of Chaos: no item drops on doodads, no item table or stats
    // on units.
    let mut d = doodads(Layout::Classic);
    d.version = 7;
    d.subversion = 9;
    d.doodads.iter_mut().for_each(|x| (x.item_table, x.item_sets) = (-1, vec![]));
    assert_eq!(parse_doodads(&d.to_bytes().unwrap(), Layout::Classic).unwrap(), d);
    let mut u = units(Layout::Classic);
    (u.version, u.subversion) = (7, 9);
    u.units.iter_mut().for_each(|x| (x.item_table, x.stats) = (-1, [0; 3]));
    assert_eq!(parse_units(&u.to_bytes().unwrap(), Layout::Classic).unwrap(), u);
    // Any level, stored in 24 bits.
    let bytes = units(Layout::Classic).to_bytes().unwrap();
    let last = parse_units(&bytes, Layout::Classic).unwrap().units.pop().unwrap();
    assert_eq!(last.random, Random::Any { level: -1, class: 3 });
    assert_eq!(FileKind::of("Maps\\X.w3x\\WAR3MAPUNITS.DOO"), FileKind::Units);
    assert_eq!(FileKind::of("war3map.doo"), FileKind::Doodads);
}

#[test]
fn bad_files() {
    let err = |b: &[u8]| parse_doodads(b, Layout::Classic).unwrap_err().to_string();
    assert!(err(b"W3E!\x08\0\0\0").contains("doesn't start with W3do"));
    assert!(err(b"W3do\x09\0\0\0\x0b\0\0\0").contains("unknown doo version 9"));
    let mut bytes = doodads(Layout::Classic).to_bytes().unwrap();
    bytes.push(0);
    assert!(err(&bytes).contains("extra byte"));
    // The other layout doesn't read; `*_any` finds the right one.
    let skins = units(Layout::Skins).to_bytes().unwrap();
    assert!(parse_units(&skins, Layout::Classic).is_err());
    assert_eq!(parse_units_any(&skins).unwrap().layout, Layout::Skins);
    assert_eq!(parse_doodads_any(&doodads(Layout::Skins).to_bytes().unwrap()).unwrap().layout, Layout::Skins);
}

#[test]
fn version_13_its_groups_turns_and_lights_back_the_same_and_through_text() {
    let light = Light { index: 2, shadows: 1, color: [255, 128, 64, 255], intensity: 1.5, shadow_start: 100.0, shadow_end: 900.0, quadratic: 0.5, linear: 0.25, damping: 0.1 };
    let reforged = Reforged { group: 7, unknown: 3, roll: 0.5, pitch: -0.25, lights: vec![light] };
    let mut d = doodads(Layout::Skins);
    d.version = 13;
    d.doodads[0].reforged = reforged.clone();
    let bytes = d.to_bytes().unwrap();
    assert_eq!(parse_doodads(&bytes, Layout::Skins).unwrap(), d);
    assert_eq!(text::from_text("war3map.doo", &text::doodads_to_text(&d), Layout::Skins).unwrap(), bytes);
    let mut u = units(Layout::Skins);
    u.version = 13;
    u.units[0].reforged = Reforged { unknown: 0, ..reforged };
    let bytes = u.to_bytes().unwrap();
    assert_eq!(parse_units(&bytes, Layout::Skins).unwrap(), u);
    assert_eq!(text::from_text("war3mapUnits.doo", &text::units_to_text(&u), Layout::Skins).unwrap(), bytes);
    // An older file has none of them.
    let errors = text::errors("war3map.doo", &text::doodads_to_text(&d).replace("version=13", "version=8"), Layout::Skins);
    assert!(errors.iter().any(|e| e.message.contains("version 13")), "{errors:?}");
}

#[test]
fn random_types_by_their_rawcodes() {
    let parse = |s: &str| RandomType::parse(Rawcode::parse(s).unwrap());
    let any = |kind, class, level| Some(RandomType { kind, class, level, listed: false });
    // The level is `0` + the level: `:` 10, `?` 15.
    assert_eq!(parse("YYU:"), any(RandomKind::Unit, 0, Some(10)));
    assert_eq!(parse("YYU0"), any(RandomKind::Unit, 0, Some(0)));
    assert_eq!(parse("YYU?"), any(RandomKind::Unit, 0, Some(15)));
    assert_eq!(parse("YYB/"), any(RandomKind::Building, 0, None));
    assert_eq!(parse("YkI:"), any(RandomKind::Item, 3, Some(10)));
    assert_eq!(parse("YoI/"), any(RandomKind::Item, 7, None));
    assert_eq!(parse("uDNR"), Some(RandomType { kind: RandomKind::Unit, class: 0, level: None, listed: true }));
    assert_eq!(parse("iDNR"), Some(RandomType { kind: RandomKind::Item, class: 0, level: None, listed: true }));
    assert_eq!(parse("bDNR"), Some(RandomType { kind: RandomKind::Building, class: 0, level: None, listed: true }));
    // Not random: another first letter, a class on a unit, no such kind or class.
    for id in ["hfoo", "YkU0", "YYX/", "YpI/", "YYU."] {
        assert_eq!(parse(id), None, "{id}");
    }
    for id in ["YYU:", "YYB/", "YkI:", "YiI0", "YYI/", "uDNR", "bDNR", "iDNR"] {
        assert_eq!(parse(id).unwrap().id().to_string(), id);
    }
}
