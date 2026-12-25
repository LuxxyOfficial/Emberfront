//! All artwork, drawn in code.

use crate::data::*;
use crate::game::{Game, Side, Unit, BASE_W, FIELD_W, SHOT_TIME, SLOTS};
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
const STEEL: u32 = 0xc3c9d1;
const IRON: u32 = 0x6c737d;
const OLIVE: u32 = 0x5d6b3a;
const GLOW: u32 = 0x8ff5ff;

pub fn team(side: Side) -> u32 {
    match side {
        Side::Player => 0x3fa9d8,
        Side::Enemy => 0xd8503f,
    }
}

/// Clothing and headgear colours for each age.
const DRESS: [(u32, u32); AGES] =
    [(HIDE, HIDE), (IRON, STEEL), (0x4a3b63, INK), (OLIVE, 0x3f4a2a), (0xdfe6ee, 0x9aa7b8)];

const TORSO: [&str; 10] = [
    "..kkkk..",
    ".kkkkkk.",
    ".kssksk.",
    ".kssssk.",
    "..kssk..",
    ".kccccs.",
    "kcctthcs",
    "kccccck.",
    "kcccccK.",
    "..cccc..",
];

const LEGS: [[&str; 4]; 2] = [
    ["..ss.ss.", "..ss.ss.", "..ss.ss.", ".kkk.kkk"],
    ["..ssss..", ".ss..ss.", "ss....ss", "kkk..kkk"],
];

const BEAST: [&str; 10] = [
    "......mmmmmmmmm.........",
    "....mmmmmmmmmmmmm.......",
    "...mmhhmmmmhhmmmmkkk....",
    "..mhhhhhhhhhhhhhhhhhk...",
    ".khhhhhhhhhhhhhhhhkhhk..",
    ".khhhhhhhhhhhhhhhhhhhhW.",
    "k.hhhhhhhhhhhhhhhhhhhWW.",
    "k.hhhhhhhhhhhhhhhhkkWW..",
    "..hhhhhhhhhhhhhhhk......",
    "...hhhkkkkkkkhhhk.......",
];

const BEAST_LEGS: [[&str; 3]; 2] = [
    ["...hh.hh.....hh.hh......", "...hh.hh.....hh.hh......", "..kkk.kkk...kkk.kkk....."],
    ["..hh...hh...hh...hh.....", ".hh.....hh.hh.....hh....", "kkk.....kkkkk.....kkk..."],
];

const HORSE: [&str; 10] = [
    "..................kk....",
    ".................khhkk..",
    "................khhhhhk.",
    "...tttttttttttthhhk.kk..",
    ".kktttttttttttthhk......",
    "kkkhttttttttttthk.......",
    "kk.hhhhhhhhhhhhhk.......",
    "k..hhhhhhhhhhhhhk.......",
    "...hhhkkkkkkkkhhk.......",
    "...hhk........khk.......",
];

fn colour(ch: u8, side: Side, age: usize) -> u32 {
    match ch {
        b'k' | b'K' => INK,
        b's' => SKIN,
        b'h' => HIDE,
        b'W' => PAPER,
        b'm' => MOSS,
        b'c' => DRESS[age].0,
        b't' => team(side),
        _ => 0xff00ff,
    }
}

/// Everything one foot soldier is made of, with `x` its left edge.
fn soldier(c: &mut Canvas, kind: usize, side: Side, x: i32, step: usize, swing: bool, lift: i32) {
    let age = age_of_unit(kind);
    let d = side.dir() as i32;
    let flip = side == Side::Enemy;
    let y = GROUND - 14 - lift;
    c.sprite(&TORSO, x, y, flip, |ch| colour(ch, side, age));
    c.sprite(&LEGS[step], x, y + 10, flip, |ch| colour(ch, side, age));
    // Columns counted from the soldier's back.
    let at = |i: i32| if flip { x + 7 - i } else { x + i };
    let span = |c: &mut Canvas, i: i32, row: i32, w: i32, h: i32, col: u32| {
        let left = if flip { at(i) - w + 1 } else { at(i) };
        c.rect(left, y + row, w, h, col);
    };
    let hat = DRESS[age].1;
    match age {
        0 => span(c, 1, 1, 6, 1, team(side)),
        1 => {
            span(c, 1, 0, 6, 2, hat);
            span(c, 3, -2, 2, 2, team(side));
        }
        2 => {
            span(c, 0, 1, 9, 1, INK);
            span(c, 2, -1, 4, 2, hat);
            span(c, 2, 0, 4, 1, team(side));
        }
        3 => {
            span(c, 1, 0, 6, 2, hat);
            span(c, 0, 2, 8, 1, hat);
            span(c, 3, 0, 2, 1, team(side));
        }
        _ => {
            span(c, 1, 0, 6, 3, hat);
            span(c, 4, 2, 4, 1, GLOW);
            span(c, 2, 0, 2, 1, team(side));
        }
    }
    // Weapon, held at the front hand (column 7, row 6).
    let (hx, hy) = (at(7), y + 6);
    let gun = |c: &mut Canvas, len: i32, col: u32| {
        c.line(hx - d * 3, hy + 1, hx + d * len, hy + if swing { -1 } else { 0 }, col);
        if swing {
            c.disc(hx + d * (len + 2), hy - 1, 1, GOLD);
        }
    };
    let blade = |c: &mut Canvas, len: i32, col: u32| {
        if swing {
            c.line(hx, hy, hx + d * len, hy + 2, col);
        } else {
            c.line(hx, hy, hx + d * (len / 3), hy - len, col);
        }
    };
    match kind {
        0 => {
            blade(c, 6, WOOD);
            let (tx, ty) = if swing { (hx + d * 6, hy + 2) } else { (hx + d * 2, hy - 6) };
            c.disc(tx, ty, 2, STONE);
        }
        1 => {
            c.line(hx, hy, hx + d * 2, hy - 4, WOOD);
            c.put(hx + d * if swing { 6 } else { 2 }, hy - 5, STONE);
        }
        3 => blade(c, 8, STEEL),
        4 => {
            gun(c, 5, WOOD);
            c.line(hx + d * 3, hy - 3, hx + d * 3, hy + 3, STEEL);
        }
        6 => blade(c, 10, STEEL),
        7 | 10 => gun(c, 7, if kind == 7 { WOOD } else { INK }),
        9 => {
            gun(c, 4, INK);
            c.line(hx + d * 4, hy, hx + d * 8, hy, STEEL);
        }
        12 => blade(c, 9, GLOW),
        13 => {
            gun(c, 4, IRON);
            c.put(hx + d * 5, hy, GLOW);
        }
        _ => gun(c, 7, GLOW),
    }
}

/// Draw a unit of any kind, centred on `x`.
fn figure(c: &mut Canvas, kind: usize, side: Side, x: i32, step: usize, swing: bool) {
    let d = side.dir() as i32;
    let flip = side == Side::Enemy;
    let age = age_of_unit(kind);
    let pal = |ch| colour(ch, side, age);
    match UNITS[kind].body {
        Body::Foot => soldier(c, kind, side, x - 4, step, swing, 0),
        Body::Beast => {
            c.sprite(&BEAST, x - 12, GROUND - 13, flip, pal);
            c.sprite(&BEAST_LEGS[step], x - 12, GROUND - 3, flip, pal);
            c.rect(x - 4, GROUND - 17, 6, 6, HIDE);
            c.rect(x - 3, GROUND - 22, 5, 5, SKIN);
            c.rect(x - 3, GROUND - 21, 5, 1, team(side));
        }
        Body::Horse => {
            c.sprite(&HORSE, x - 12, GROUND - 14, flip, pal);
            c.sprite(&BEAST_LEGS[step], x - 12, GROUND - 4, flip, pal);
            c.rect(x - 4, GROUND - 19, 7, 8, STEEL);
            c.rect(x - 3, GROUND - 24, 5, 5, IRON);
            c.rect(x - 2, GROUND - 27, 3, 3, team(side));
            let reach = if swing { 17 } else { 13 };
            c.line(x - d * 4, GROUND - 13, x + d * reach, GROUND - if swing { 13 } else { 19 }, PAPER);
        }
        Body::Cannon => {
            soldier(c, 7, side, x - d * 8 - 4, step, false, 0);
            c.line(x - d * 3, GROUND - 9, x + d * 10, GROUND - 13, INK);
            for o in -2..=2 {
                c.line(x - d * 4, GROUND - 9 + o, x + d * 9, GROUND - 12 + o, IRON);
            }
            c.disc(x + d, GROUND - 5, 5, WOOD);
            c.disc(x + d, GROUND - 5, 2, INK);
            if swing {
                c.disc(x + d * 14, GROUND - 14, 3, GOLD);
            }
        }
        Body::Tank => {
            c.rect(x - 14, GROUND - 7, 28, 7, INK);
            for i in 0..4 {
                c.disc(x - 10 + i * 7 + step as i32, GROUND - 3, 2, IRON);
            }
            c.rect(x - 12, GROUND - 13, 24, 6, OLIVE);
            c.rect(x - 7, GROUND - 19, 13, 6, OLIVE);
            c.rect(x - 3, GROUND - 17, 5, 2, team(side));
            let barrel = if d > 0 { x + 6 } else { x - 16 };
            c.rect(barrel, GROUND - 17, 10, 2, IRON);
            if swing {
                c.disc(x + d * 19, GROUND - 16, 3, GOLD);
            }
        }
        Body::Mech => {
            let s = step as i32 * 3;
            for leg in [-7 + s, 5 - s] {
                c.line(x - d * 2, GROUND - 14, x + leg, GROUND - 7, IRON);
                c.line(x + leg, GROUND - 7, x + leg, GROUND - 1, STEEL);
                c.rect(x + leg - 3, GROUND - 2, 7, 2, IRON);
            }
            c.rect(x - 10, GROUND - 27, 20, 14, 0xdfe6ee);
            c.rect(x - 10, GROUND - 16, 20, 3, team(side));
            c.rect(x + d * 4 - 3, GROUND - 24, 6, 3, GLOW);
            let barrel = if d > 0 { x + 8 } else { x - 16 };
            c.rect(barrel, GROUND - 19, 8, 3, IRON);
            if swing {
                c.disc(x + d * 19, GROUND - 18, 3, GLOW);
            }
        }
        Body::Giant => {
            soldier(c, 13, side, x - 4, step, swing, 8);
            c.rect(x - 7, GROUND - 10, 14, 4, GOLD);
            c.rect(x - 6 + step as i32, GROUND - 7, 4, 7, 0x9aa7b8);
            c.rect(x + 2 - step as i32, GROUND - 7, 4, 7, 0x9aa7b8);
            c.rect(x - 9, GROUND - 17, 3, 8, GOLD);
            c.rect(x + 6, GROUND - 17, 3, 8, GOLD);
        }
    }
}

fn height(kind: usize) -> i32 {
    match UNITS[kind].body {
        Body::Foot => 17,
        Body::Cannon => 18,
        Body::Tank => 21,
        Body::Beast => 24,
        Body::Horse => 29,
        Body::Mech => 30,
        Body::Giant => 25,
    }
}

pub fn unit(c: &mut Canvas, u: &Unit, time: f32) {
    let step = if u.walking { ((time * 6.0) as usize + u.id as usize) % 2 } else { 0 };
    let lunge = if u.swing > 0.0 { u.side.dir() as i32 * 2 } else { 0 };
    let x = u.x.round() as i32 + lunge;
    figure(c, u.kind, u.side, x, step, u.swing > 0.0);
    if u.hp < u.max_hp {
        let bar = UNITS[u.kind].width() as i32;
        let top = GROUND - height(u.kind) - 4;
        c.rect(x - bar / 2, top, bar, 2, INK);
        c.rect(x - bar / 2, top, (bar as f32 * (u.hp / u.max_hp).max(0.0)).ceil() as i32, 2, team(u.side));
    }
}

/// Small picture for a training button, its feet near `floor`.
pub fn portrait(c: &mut Canvas, kind: usize, x: i32, floor: i32) {
    // Draw the figure on its own sheet and copy it over, so that nothing on the
    // battlefield can show through or bite into it.
    thread_local!(static SHEET: std::cell::RefCell<Canvas> = Default::default());
    // Not a colour the art ever uses: real colours leave the top byte empty.
    const CLEAR: u32 = 0xff00_0000;
    const MID: i32 = 40;
    SHEET.with_borrow_mut(|sheet| {
        sheet.rect(MID - 24, GROUND - 40, 48, 44, CLEAR);
        figure(sheet, kind, Side::Player, MID, 0, false);
        for py in GROUND - 40..GROUND + 4 {
            for px in MID - 24..MID + 24 {
                let colour = sheet.px[(py * crate::gfx::W + px) as usize];
                if colour != CLEAR {
                    c.put(x + px - MID, py - (GROUND - floor), colour);
                }
            }
        }
    });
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

/// Sky, hills and ground. The sky follows the player's age; hills drift with
/// the camera for a sense of depth.
pub fn background(c: &mut Canvas, age: usize, cam: i32, time: f32) {
    let (top, low) = [
        (0x2d3a5c, 0xf2a96b),
        (0x35507a, 0xc8d8e0),
        (0x3a2f55, 0xe8917a),
        (0x3b4147, 0xb6ab92),
        (0x0b0d2a, 0x3d4f8f),
    ][age];
    c.ox = 0;
    for y in 0..GROUND {
        c.rect(0, y, W, 1, mix(top, low, (y as f32 / GROUND as f32).powi(2)));
    }
    if age == AGES - 1 {
        for i in 0..70 {
            c.put((i * 137) % W, 50 + (i * 53) % 110, PAPER);
        }
    }
    c.disc(360 - cam / 10, 96, 14, if age == AGES - 1 { 0xc9d6ff } else { 0xffe2a0 });
    for x in 0..W {
        let far = ridge(x + cam / 4, 188, 62, 190, 40);
        c.rect(x, far, 1, GROUND - far, mix(low, top, 0.55));
        let near = ridge(x + cam / 2, 214, 34, 120, 13);
        c.rect(x, near, 1, GROUND - near, mix(low, top, 0.8));
    }
    for i in 0..3 {
        let x = ((time * (3.0 + i as f32) + 170.0 * i as f32) as i32 - cam / 3).rem_euclid(W + 80) - 40;
        let y = 92 + i * 17;
        c.rect(x, y, 34, 4, mix(low, PAPER, 0.3));
        c.rect(x + 8, y - 3, 18, 3, mix(low, PAPER, 0.3));
    }
    c.rect(0, GROUND, W, H - GROUND, 0x6e4a2e);
    c.rect(0, GROUND, W, 3, MOSS);
    c.ox = -cam;
    for i in 0..170 {
        let x = (i * 83) % FIELD_W as i32;
        let y = GROUND + 6 + (i * 37) % (H - GROUND - 8);
        c.rect(x, y, 2, 1, 0x8c6540);
    }
}

/// World position of a turret slot.
pub fn slot_pos(side: Side, slot: usize) -> (i32, i32) {
    let x = 30;
    let y = GROUND - 26 - slot as i32 * 17;
    match side {
        Side::Player => (x, y),
        Side::Enemy => (FIELD_W as i32 - x, y),
    }
}

pub fn base(c: &mut Canvas, side: Side, age: usize, hp_frac: f32) {
    let w = BASE_W as i32;
    let mx = |x: i32, width: i32| match side {
        Side::Player => x,
        Side::Enemy => FIELD_W as i32 - x - width,
    };
    let block = |c: &mut Canvas, x: i32, top: i32, width: i32, h: i32, col: u32| {
        c.rect(mx(x, width), GROUND - top, width, h, col);
    };
    let wall = [STONE, 0x9a948c, 0xa5654a, 0x7d807a, 0xcfd8e6][age];
    // A tower that carries the turret slots, stepped in the first age.
    if age == 0 {
        for (top, width) in [(78, 18), (58, 28), (40, 38), (24, 42)] {
            block(c, 0, top, width, top, wall);
            block(c, 0, top, width, 2, 0xaaa69f);
        }
    } else {
        block(c, 0, 82, 30, 82, wall);
        block(c, 30, 40, 12, 40, wall);
        block(c, 26, 82, 4, 82, mix(wall, INK, 0.3));
    }
    match age {
        0 => {
            for i in 0..3 {
                block(c, 34 + i * 4, 18 - i * 2, 3, 18 - i * 2, WOOD);
            }
        }
        1 => {
            for i in 0..4 {
                block(c, i * 8, 89, 5, 7, wall);
            }
            for i in 0..2 {
                block(c, 31 + i * 7, 46, 4, 6, wall);
            }
        }
        2 => {
            block(c, 0, 90, 30, 8, 0x4a3b63);
            block(c, 3, 96, 24, 6, 0x4a3b63);
            for row in 0..6 {
                block(c, 0, 76 - row * 13, 30, 1, 0x7d4634);
            }
        }
        3 => {
            block(c, 0, 88, 30, 6, OLIVE);
            for i in 0..5 {
                block(c, i * 9, 6, 7, 6, 0xb59f6a);
            }
            block(c, 5, 74, 14, 3, INK);
        }
        _ => {
            block(c, 0, 90, 30, 8, IRON);
            block(c, 12, 104, 3, 14, STEEL);
            block(c, 11, 108, 5, 4, GLOW);
            for row in 0..4 {
                block(c, 3, 72 - row * 18, 20, 2, GLOW);
            }
        }
    }
    // Doorway, banner.
    block(c, 8, 16, 16, 16, INK);
    block(c, 10, 19, 12, 3, INK);
    if age < 4 {
        block(c, 6, 114, 2, 30, WOOD);
    }
    block(c, 8, if age < 4 { 113 } else { 100 }, 14, 9, team(side));
    if hp_frac < 0.66 {
        for i in 0..12 {
            c.put(mx(14 + i / 2, 1), GROUND - 52 + i, INK);
        }
    }
    if hp_frac < 0.33 {
        for i in 0..14 {
            c.put(mx(w - 20 - i / 3, 1), GROUND - 34 + i, INK);
        }
        c.disc(mx(20, 1), GROUND - 92, 4, 0x4a4248);
        c.disc(mx(24, 1), GROUND - 102, 5, 0x6a626a);
    }
}

pub fn turret(c: &mut Canvas, side: Side, slot: usize, kind: usize, level: u8) {
    let (x, y) = slot_pos(side, slot);
    let d = side.dir() as i32;
    let (age, nth) = (kind / 3, kind % 3);
    c.rect(x - 7, y + 3, 14, 4, [WOOD, IRON, INK, OLIVE, STEEL][age]);
    let barrel = |c: &mut Canvas, dy: i32, len: i32, thick: i32, col: u32| {
        for o in 0..thick {
            c.line(x, y - dy + o, x + d * len, y - dy - 2 + o, col);
        }
    };
    match (age, nth) {
        (0, 2) | (1, 0) | (1, 1) => {
            // Throwing arm.
            c.rect(x - 4, y - 1, 9, 4, WOOD);
            c.line(x, y, x - d * 6, y - 8, WOOD);
            c.disc(x - d * 7, y - 9, 2, if kind == 4 { 0xff8a3c } else { STONE });
        }
        (0, _) => {
            c.rect(x - 1, y - 6, 3, 10, HIDE);
            barrel(c, 4, 8, 2, WOOD);
            c.disc(x + d * 8, y - 7, 2, if nth == 0 { STONE } else { MOSS });
        }
        (1, _) => {
            c.disc(x, y - 2, 5, INK);
            c.rect(x - 4, y - 8, 9, 2, IRON);
            c.disc(x, y - 7, 2, 0xff8a3c);
        }
        (2, _) => {
            barrel(c, 4, 8 + nth as i32 * 2, 2 + nth as i32, INK);
            c.disc(x, y, 3, WOOD);
        }
        (3, _) => {
            c.rect(x - 4, y - 5, 8, 8, OLIVE);
            barrel(c, 3, 11, 2, IRON);
            if nth == 2 {
                barrel(c, -1, 11, 2, IRON);
            } else if nth == 1 {
                c.disc(x + d * 11, y - 5, 2, 0xd8503f);
            }
        }
        _ => {
            c.disc(x, y - 2, 4 + nth as i32, 0xdfe6ee);
            barrel(c, 2, 9, 2, IRON);
            c.disc(x + d * 10, y - 4, 1 + nth as i32, GLOW);
        }
    }
    for i in 0..level as i32 {
        c.rect(x - 6 + i * 4, y + 4, 2, 2, GOLD);
    }
}

pub fn empty_slot(c: &mut Canvas, side: Side, slot: usize, locked: bool) {
    let (x, y) = slot_pos(side, slot);
    if locked {
        c.frame(x - 6, y - 3, 12, 10, STONE_DARK);
    } else {
        c.rect(x - 7, y + 3, 14, 4, WOOD);
    }
}

/// Draw a base with its turret slots.
pub fn camp(c: &mut Canvas, g: &Game, side: Side) {
    let p = g.player(side);
    base(c, side, p.age, p.base_hp / p.base_max());
    for s in 0..SLOTS {
        match p.turrets[s] {
            Some(t) => turret(c, side, s, t.kind, t.level),
            None => empty_slot(c, side, s, s >= p.unlocked_slots),
        }
    }
}

pub fn effects(c: &mut Canvas, g: &Game) {
    for s in &g.shots {
        let t = (s.age / SHOT_TIME).clamp(0.0, 1.0);
        let (sx, sy) = match s.turret {
            Some((slot, _)) => {
                let (x, y) = slot_pos(s.side, slot);
                (x as f32, y as f32 - 6.0)
            }
            None => (s.from_x, GROUND as f32 - 9.0),
        };
        let x = sx + (s.to_x - sx) * t;
        let straight = sy + (GROUND as f32 - 7.0 - sy) * t;
        let arc = if s.era < 2 { (t * (1.0 - t)) * 40.0 } else { 0.0 };
        let (x, y) = (x as i32, (straight - arc) as i32);
        match s.era {
            0 => c.disc(x, y, 1, 0xd8d2c4),
            1 => c.line(x, y, x - s.side.dir() as i32 * 4, y, PAPER),
            2 => c.disc(x, y, 2, INK),
            3 => c.line(x, y, x - s.side.dir() as i32 * 6, y, GOLD),
            _ => c.line(x, y, x - s.side.dir() as i32 * 10, y, GLOW),
        }
    }
    for s in &g.sweeps {
        let d = s.side.dir() as i32;
        let x = s.x as i32;
        match s.era {
            0 => {
                let step = (g.time * 14.0) as usize % 2;
                for i in 0..4 {
                    let bx = x - 12 - d * i * 21;
                    let flip = s.side == Side::Enemy;
                    c.sprite(&BEAST, bx, GROUND - 13, flip, |ch| colour(ch, s.side, 0));
                    c.sprite(&BEAST_LEGS[(step + i as usize) % 2], bx, GROUND - 3, flip, |ch| colour(ch, s.side, 0));
                }
            }
            1 => {
                for i in 0..60 {
                    let px = x - d * (i * 7 % 90);
                    let py = 60 + (i * 41 + (g.time * 400.0) as i32) % (GROUND - 66);
                    c.line(px, py, px + d * 3, py + 6, PAPER);
                }
            }
            2 => {
                for i in 0..24 {
                    let px = x - d * (i * 11 % 120);
                    let py = GROUND - 8 - (i * 17 + (g.time * 60.0) as i32) % 40;
                    c.rect(px - 2, py, 5, 1, 0x7dff8a);
                    c.rect(px, py - 2, 1, 5, 0x7dff8a);
                }
            }
            3 => {
                c.rect(x - 16, 66, 30, 5, IRON);
                c.rect(x - 4, 60, 8, 16, OLIVE);
                for i in 0..3 {
                    let px = x - d * i * 18;
                    c.disc(px, 90 + (i * 40 + (g.time * 300.0) as i32) % 110, 2, INK);
                    c.disc(px, GROUND - 6, 7 - i * 2, 0xff8a3c);
                }
            }
            _ => {
                c.rect(x - 7, 46, 14, GROUND - 46, 0x3d6fb0);
                c.rect(x - 4, 46, 8, GROUND - 46, GLOW);
                c.rect(x - 1, 46, 2, GROUND - 46, PAPER);
                c.disc(x, GROUND - 3, 10, GLOW);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Troops walking underneath the training buttons used to eat holes in the
    /// icons drawn on them.
    #[test]
    fn button_icons_ignore_what_is_behind_them() {
        for kind in 0..UNITS.len() {
            let (x, floor) = (100, 40);
            let mut clear = Canvas::default();
            let mut busy = Canvas::default();
            // The very same figure, standing on the field below the button.
            figure(&mut busy, kind, Side::Player, x, 0, false);
            portrait(&mut clear, kind, x, floor);
            portrait(&mut busy, kind, x, floor);
            let area = (floor - 32) as usize * crate::gfx::W as usize..floor as usize * crate::gfx::W as usize;
            assert_eq!(clear.px[area.clone()], busy.px[area.clone()], "{}", UNITS[kind].name);
            assert!(clear.px[area].iter().any(|&p| p != 0), "{} drew nothing", UNITS[kind].name);
        }
    }
}
