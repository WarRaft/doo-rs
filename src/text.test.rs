use super::*;
use crate::tests::{doodads, units};

#[test]
fn text_reads_back_to_the_same_bytes() {
    for layout in [Layout::Classic, Layout::Skins] {
        let d = doodads(layout);
        let text = doodads_to_text(&d);
        assert_eq!(from_text("war3map.doo", &text, layout).unwrap(), d.to_bytes().unwrap(), "{text}");
        assert_eq!(text.contains("skin="), layout == Layout::Skins);
        let u = units(layout);
        let text = units_to_text(&u);
        assert_eq!(from_text("war3mapUnits.doo", &text, layout).unwrap(), u.to_bytes().unwrap(), "{text}");
    }
    let text = doodads_to_text(&doodads(Layout::Classic));
    for part in [
        "[doodads]\nversion=8\nsubversion=11\nspecial_version=0\n\n[doodad]\nid=LTlt\nvariation=2\nx=-1024\ny=512.5\nz=0\nangle=4.712389\nscale=1,1,1\nflags=2\nlife=100\nitem_table=-1\nnumber=0\n",
        "z=0x7FC00001\n",
        "set=50,ratf,50,0x00000000\nset=\n",
        "[special]\nid=ZTx2\nvariation=0\nx=12\ny=40\n",
    ] {
        assert!(text.contains(part), "{part:?} in\n{text}");
    }
    let text = units_to_text(&units(Layout::Classic));
    for part in [
        "flags=2\nplayer=1\nunknown=0,0\nhp=-1\nmana=-1\nitem_table=-1\nset=100,rde1\ngold=12500\ntarget_acquisition=-1\nlevel=3\nstats=20,15,18\nitem=0,ratf\nability=AHhb,1,2\nrandom=any,0,0\ncolor=-1\nwaygate=-1\nnumber=7\n",
        "random=table\nchoice=60,0x5959552F\nchoice=40,hfoo\n",
        "random=group,1,2\n",
        "random=none,641\n",
        "random=any,-1,3\n",
    ] {
        assert!(text.contains(part), "{part:?} in\n{text}");
    }
    assert!(is_placement_text(&bni_rs::parse(&text)));
}

#[test]
fn left_out_fields_take_world_editors_defaults() {
    let p = units_from_text("[units]\n[unit]\nid=hfoo\nplayer=3\n", Layout::Classic);
    let u = &p.file.unwrap().units[0];
    assert_eq!((u.placement.id, u.player, u.gold, u.hp, u.level), (Rawcode(*b"hfoo"), 3, 12500, -1, 1));
}

#[test]
fn errors_in_the_text() {
    let lines = |t: &str, name: &str| -> Vec<(usize, String)> {
        from_text(name, t, Layout::Classic).unwrap_err().into_iter().map(|e| (e.line, e.message)).collect()
    };
    let e = lines("[doodads]\nversion=9\n[doodad]\nid=ab\nskin=XXXX\nlife=300\nwhat=1\n[thing]\n", "war3map.doo");
    assert_eq!(e.iter().map(|x| x.0).collect::<Vec<_>>(), [2, 4, 5, 6, 7, 8], "{e:?}");
    assert!(e[2].1.contains("1.32"), "{e:?}");
    let e = lines("[units]\nsubversion=9\n[unit]\nstats=1,2,3\nrandom=maybe\nchoice=1,hfoo\nitem=x,ratf\n", "war3mapUnits.doo");
    assert_eq!(e.iter().map(|x| x.0).collect::<Vec<_>>(), [4, 5, 6, 7], "{e:?}");
    assert!(lines("[units]\n", "war3map.doo")[0].1.contains("starts with [doodads]"));
}

#[test]
fn an_uprooted_ancients_owner() {
    // The owner's high half: 1 for an Ancient that starts uprooted.
    let mut u = units(Layout::Classic);
    (u.units[0].player, u.units[0].uprooted) = (1, 1);
    let bytes = u.to_bytes().unwrap();
    assert!(bytes.windows(4).any(|w| w == 0x10001u32.to_le_bytes()));
    let back = crate::parse_units(&bytes, Layout::Classic).unwrap();
    assert_eq!((back.units[0].player, back.units[0].uprooted), (1, 1));
    let text = units_to_text(&u);
    assert!(text.contains("player=1\nuprooted=1\nunknown=0,0\n"), "{text}");
    assert_eq!(from_text("war3mapUnits.doo", &text, Layout::Classic).unwrap(), bytes);
}
