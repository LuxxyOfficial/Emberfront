//! All artwork, drawn in code.

use crate::game::{Game, Side, Unit, UnitKind, BASE_W, FIELD_W, SHOT_TIME};
use crate::gfx::{Canvas, H, W};

pub const GROUND: i32 = 222;

pub const INK: u32 = 0x241c1c;
pub const PAPER: u32 = 0xf4e9d0;
pub const GOLD: u32 = 0xffd45e;
const SKIN: u32 = 0xe0a878;
const HIDE: u32 = 0x8a5a34;
const WOOD: u32 = 0x6b4226;
const STONE: u32 = 0x8d8a85;
const STONE_DARK: u32 = 0x5d5a58;
const MOSS: u32 = 0x5f8a3c;

pub fn team(side: Side) -> u32 {
    match side {
        Side::Player => 0x3fa9d8,
        Side::Enemy => 0xd8503f,
    }
}

fn colour(ch: u8, side: Side) -> u32 {
    match ch {
        b'k' => INK,
        b's' => SKIN,
        b'h' => HIDE,
        b'w' => WOOD,
        b'g' => STONE,
        b'd' => STONE_DARK,
        b'm' => MOSS,
        b'W' => PAPER,
        b't' => team(side),
        _ => 0xff00ff,
    }
}

const CLUBBER: [&str; 12] = [
    "..kkkk......",
    ".kttttk.....",
    ".kssksk.gg..",
    ".kssssk.gdg.",
    "..kssk..ggg.",
    ".khhhhk.w...",
    "khhtthhsw...",
    "kshhhhk.....",
    "kshhhhk.....",
    "..hhhhh.....",
    "............",
    "............",
];

const CLUBBER_SWING: [&str; 12] = [
    "..kkkk......",
    ".kttttk.....",
    ".kssksk.....",
    ".kssssk.....",
    "..kssk......",
    ".khhhhk.....",
    "khhtthhswwgg",
    "kshhhhk..ggg",
    "kshhhhk..gdg",
    "..hhhhh.....",
    "............",
    "............",
];

const SLINGER: [&str; 12] = [
    "..kkkk......",
    ".kttttk.....",
    ".kssksk..g..",
    ".kssssk.w...",
    "..kssk..w...",
    ".khttk.w....",
    "khhtthsk....",
    "kshhttk.....",
    "kshhhhk.....",
    "..hhhh......",
    "............",
    "............",
];

const LEGS: [[&str; 4]; 2] = [
    ["..ss.ss.....", "..ss.ss.....", "..ss.ss.....", ".kkk.kkk...."],
    ["...ssss.....", "..ss..ss....", ".ss....ss...", "kkk....kkk.."],
];

const MOSSBACK: [&str; 18] = [
    "..........kkkk..........",
    ".........kttttk.........",
    ".........kssksk.........",
    ".......w..kssk..........",
    ".......w.khhhhks........",
    "......mmmmhtthmm........",
    "....mmmmmmmmmmmmm.......",
    "...mmhhmmmmhhmmmmkkk....",
    "..mhhhhhhhhhhhhhhhhhk...",
    ".khhhhhhhhhhhhhhhhkhhk..",
    ".khhhhhhhhhhhhhhhhhhhhW.",
    "k.hhhhhhhhhhhhhhhhhhhWW.",
    "k.hhhhhhhhhhhhhhhhkkWW..",
    "..hhhhhhhhhhhhhhhk......",
    "...hhhkkkkkkkhhhk.......",
    "........................",
    "........................",
    "........................",
];

const BEAST_LEGS: [[&str; 3]; 2] = [
    ["...hh.hh.....hh.hh......", "...hh.hh.....hh.hh......", "..kkk.kkk...kkk.kkk....."],
    ["..hh...hh...hh...hh.....", ".hh.....hh.hh.....hh....", "kkk.....kkkkk.....kkk..."],
];

pub fn unit(c: &mut Canvas, u: &Unit, time: f32) {
    let side = u.side;
    let flip = side == Side::Enemy;
    let pal = |ch| colour(ch, side);
    let step = if u.walking { ((time * 6.0) as usize + u.id as usize) % 2 } else { 0 };
    let (w, h) = match u.kind {
        UnitKind::Mossback => (24, 18),
        _ => (12, 14),
    };
    let lunge = if u.swing > 0.0 { side.dir() as i32 * 2 } else { 0 };
    let x = u.x.round() as i32 - w / 2 + lunge;
    let y = GROUND - h;
    match u.kind {
        UnitKind::Mossback => {
            c.sprite(&MOSSBACK, x, y, flip, pal);
            c.sprite(&BEAST_LEGS[step], x, GROUND - 3, flip, pal);
        }
        kind => {
            let body = match kind {
                UnitKind::Slinger => &SLINGER,
                _ if u.swing > 0.0 => &CLUBBER_SWING,
                _ => &CLUBBER,
            };
            c.sprite(body, x, y, flip, pal);
            c.sprite(&LEGS[step], x, GROUND - 4, flip, pal);
        }
    }
    let max = u.max_hp;
    if u.hp < max {
        let bar = w - 2;
        c.rect(x + 1, y - 3, bar, 2, INK);
        c.rect(x + 1, y - 3, (bar as f32 * (u.hp / max).max(0.0)).ceil() as i32, 2, team(side));
    }
}

/// Small portrait for a training button.
pub fn portrait(c: &mut Canvas, kind: UnitKind, x: i32, y: i32) {
    let fake = Unit {
        id: 0, kind, side: Side::Player, x: x as f32, hp: kind.stats().hp, max_hp: kind.stats().hp,
        cooldown: 0.0, walking: false, swing: 0.0,
    };
    let pal = |ch| colour(ch, fake.side);
    match kind {
        UnitKind::Mossback => {
            c.sprite(&MOSSBACK, x - 12, y, false, pal);
            c.sprite(&BEAST_LEGS[0], x - 12, y + 15, false, pal);
        }
        _ => {
            let body = if kind == UnitKind::Slinger { &SLINGER } else { &CLUBBER };
            c.sprite(body, x - 5, y + 4, false, pal);
            c.sprite(&LEGS[0], x - 5, y + 14, false, pal);
        }
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| {
        let x = ((a >> shift) & 255) as f32;
        let y = ((b >> shift) & 255) as f32;
        ((x + (y - x) * t) as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

fn ridge(x: i32, base: i32, amp: i32, period: i32, seed: i32) -> i32 {
    let tri = |x: i32, p: i32| ((x % p) - p / 2).abs() * amp / (p / 2);
    base - (tri(x + seed, period) * 2 + tri(x + seed * 3, period / 3 + 7)) / 3
}

pub fn background(c: &mut Canvas, time: f32) {
    for y in 0..GROUND {
        let col = mix(0x2d3a5c, 0xf2a96b, (y as f32 / GROUND as f32).powi(2));
        c.rect(0, y, W, 1, col);
    }
    c.disc(360, 92, 14, 0xffe2a0);
    for x in 0..W {
        let far = ridge(x, 188, 62, 190, 40);
        c.rect(x, far, 1, GROUND - far, 0x7a5a72);
        let near = ridge(x, 214, 34, 120, 13);
        c.rect(x, near, 1, GROUND - near, 0x55435a);
    }
    for i in 0..3 {
        let x = ((time * (3.0 + i as f32) + 170.0 * i as f32) as i32).rem_euclid(W + 80) - 40;
        let y = 70 + i * 19;
        c.rect(x, y, 34, 4, 0xc9a7a0);
        c.rect(x + 8, y - 3, 18, 3, 0xc9a7a0);
    }
    c.rect(0, GROUND, W, H - GROUND, 0x6e4a2e);
    c.rect(0, GROUND, W, 3, MOSS);
    for i in 0..90 {
        let x = (i * 83) % W;
        let y = GROUND + 6 + (i * 37) % (H - GROUND - 8);
        c.rect(x, y, 2, 1, 0x8c6540);
    }
}

/// Screen position of a turret slot on a base.
pub fn slot_pos(side: Side, slot: usize) -> (i32, i32) {
    let x = 30;
    let y = GROUND - 26 - slot as i32 * 17;
    match side {
        Side::Player => (x, y),
        Side::Enemy => (FIELD_W as i32 - x, y),
    }
}

/// The Flint Age camp: a rock outcrop, a palisade and a banner.
pub fn base(c: &mut Canvas, side: Side, hp_frac: f32) {
    let w = BASE_W as i32;
    let mx = |x: i32, width: i32| match side {
        Side::Player => x,
        Side::Enemy => W - x - width,
    };
    // Rock outcrop, stepped.
    for (top, width) in [(62, 18), (50, 28), (36, 36), (22, 42)] {
        c.rect(mx(0, width), GROUND - top, width, top, STONE);
        c.rect(mx(0, width), GROUND - top, width, 2, 0xaaa69f);
        c.rect(mx(width - 4, 4), GROUND - top + 2, 4, top - 2, STONE_DARK);
    }
    // Cave mouth.
    c.rect(mx(8, 16), GROUND - 16, 16, 16, INK);
    c.rect(mx(10, 12), GROUND - 19, 12, 3, INK);
    // Palisade stakes at the front.
    for i in 0..3 {
        let x = 34 + i * 4;
        c.rect(mx(x, 3), GROUND - 18 + i * 2, 3, 18 - i * 2, WOOD);
        c.put(mx(x + 1, 1), GROUND - 19 + i * 2, WOOD);
    }
    c.rect(mx(33, w - 33), GROUND - 10, w - 33, 2, HIDE);
    // Banner.
    c.rect(mx(6, 2), GROUND - 94, 2, 34, WOOD);
    c.rect(mx(8, 14), GROUND - 93, 14, 9, team(side));
    // Damage cracks and smoke.
    if hp_frac < 0.66 {
        for i in 0..12 {
            c.put(mx(14 + i / 2, 1), GROUND - 48 + i, INK);
        }
    }
    if hp_frac < 0.33 {
        for i in 0..14 {
            c.put(mx(28 - i / 3, 1), GROUND - 34 + i, INK);
        }
        c.disc(mx(20, 1), GROUND - 70, 4, 0x4a4248);
        c.disc(mx(24, 1), GROUND - 80, 5, 0x6a626a);
    }
}

pub fn turret(c: &mut Canvas, side: Side, slot: usize, tar: bool, level: u8) {
    let (x, y) = slot_pos(side, slot);
    let d = side.dir() as i32;
    c.rect(x - 7, y + 3, 14, 4, WOOD);
    if tar {
        c.disc(x, y - 1, 5, INK);
        c.rect(x - 4, y - 7, 9, 2, STONE_DARK);
        c.disc(x, y - 6, 2, 0x3a2f3f);
    } else {
        c.rect(x - 1, y - 6, 3, 10, HIDE);
        for i in 0..7 {
            c.put(x + d * i, y - 5 - i / 3, WOOD);
            c.put(x + d * i, y - 4 - i / 3, WOOD);
        }
        c.disc(x + d * 7, y - 8, 2, STONE);
    }
    for i in 0..level as i32 {
        c.rect(x - 6 + i * 4, y + 4, 2, 2, GOLD);
    }
}

pub fn empty_slot(c: &mut Canvas, side: Side, slot: usize, locked: bool) {
    let (x, y) = slot_pos(side, slot);
    if !locked {
        c.rect(x - 7, y + 3, 14, 4, WOOD);
    } else {
        c.frame(x - 6, y - 3, 12, 10, STONE_DARK);
    }
}

pub fn effects(c: &mut Canvas, g: &Game) {
    for s in &g.shots {
        let t = (s.age / SHOT_TIME).clamp(0.0, 1.0);
        let (sx, sy) = match s.from_turret {
            Some(slot) => {
                let side = if s.from_x < FIELD_W / 2.0 { Side::Player } else { Side::Enemy };
                let (x, y) = slot_pos(side, slot);
                (x as f32, y as f32 - 8.0)
            }
            None => (s.from_x, GROUND as f32 - 12.0),
        };
        let x = sx + (s.to_x - sx) * t;
        let y = sy + (GROUND as f32 - 7.0 - sy) * t - (t * (1.0 - t)) * 40.0;
        let (r, col) = if s.tar { (3, INK) } else { (1, 0xd8d2c4) };
        c.disc(x as i32, y as i32, r, col);
    }
    for s in &g.stampedes {
        let flip = s.side == Side::Enemy;
        let step = (g.time * 14.0) as usize % 2;
        for i in 0..4 {
            let x = s.x as i32 - 12 - s.side.dir() as i32 * i * 21;
            let y = GROUND - 17 - (i % 2) * 2;
            // Riderless beasts: skip the rider's rows.
            c.sprite(&MOSSBACK[5..], x, y + 5, flip, |ch| colour(ch, s.side));
            c.sprite(&BEAST_LEGS[(step + i as usize) % 2], x, y + 15, flip, |ch| colour(ch, s.side));
            c.disc(x + 12 - s.side.dir() as i32 * 16, GROUND - 3, 3, 0xc7a37c);
        }
    }
}
