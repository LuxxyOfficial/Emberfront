//! The computer opponent. Like the original's, it does not earn or spend gold:
//! it sends troops at random moments, moves up an age on a fixed clock and
//! builds turrets to a timetable. That gives you something to get ahead of:
//! every unit it sends is money and XP if you handle it well.

use crate::data::*;
use crate::game::{Game, Side};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
    Brutal,
}

/// How hard the script pushes. `NORMAL` follows the original's script, except
/// that its ages last 240 seconds rather than 200. `HARD` and `BRUTAL` boost
/// enemy health and damage by 1.2 and 1.4, gentler than the original's Harder
/// (1.3) and Impossible (2). `EASY` is our own.
struct Pace {
    /// Enemy health and damage.
    strength: f32,
    /// Chance each second of deciding to send a unit, out of 100.
    send: u32,
    /// Most units it keeps in play.
    army: usize,
    /// Seconds spent in each age.
    age_time: f32,
    /// When its first turret appears.
    first_turret: f32,
}

impl Difficulty {
    pub const ALL: [Difficulty; 4] =
        [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard, Difficulty::Brutal];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Normal => "NORMAL",
            Difficulty::Hard => "HARD",
            Difficulty::Brutal => "BRUTAL",
        }
    }
    fn pace(self) -> Pace {
        let normal = Pace { strength: 1.0, send: 30, army: 6, age_time: 240.0, first_turret: 25.0 };
        match self {
            Difficulty::Easy => {
                Pace { strength: 0.8, send: 22, army: 4, age_time: 260.0, first_turret: 8.0 }
            }
            Difficulty::Normal => normal,
            Difficulty::Hard => Pace { strength: 1.2, ..normal },
            Difficulty::Brutal => Pace { strength: 1.4, ..normal },
        }
    }
    pub fn strength(self) -> f32 {
        self.pace().strength
    }
    pub fn new_game(self) -> Game {
        let mut game = Game::default();
        game.players[1].strength = self.strength();
        game
    }
}

/// Seconds into an age at which each kind of unit starts to appear.
const SECOND_UNIT: f32 = 37.5;
const THIRD_UNIT: f32 = 125.0;

/// One timetable entry: slots to clear, then a turret to put up.
struct Build {
    at: f32,
    clear: &'static [usize],
    slot: usize,
    turret: usize,
}

const fn b(at: f32, clear: &'static [usize], slot: usize, turret: usize) -> Build {
    Build { at, clear, slot, turret }
}

/// The original's turret timetable, per age.
const TIMETABLE: [&[Build]; AGES] = [
    &[b(25.0, &[], 0, 0), b(100.0, &[0], 0, 1), b(150.0, &[0], 0, 2)],
    &[b(25.0, &[0], 0, 3), b(100.0, &[0], 0, 5), b(150.0, &[], 1, 4)],
    &[b(25.0, &[0], 0, 6), b(100.0, &[1], 1, 6), b(150.0, &[1, 0], 2, 8)],
    &[b(125.0, &[], 0, 9), b(175.0, &[2, 0], 1, 10)],
    &[b(125.0, &[], 0, 12), b(300.0, &[1, 0, 2], 1, 13), b(500.0, &[1, 0, 2], 3, 14)],
];

#[derive(Clone, Debug)]
pub struct Ai {
    pub difficulty: Difficulty,
    side: Side,
    rng: u32,
    /// Seconds since it entered its current age.
    clock: f32,
    /// Time until the next once-a-second decision.
    think: f32,
    wants_unit: bool,
}

impl Ai {
    pub fn new(side: Side, difficulty: Difficulty, seed: u32) -> Self {
        // Mix the seed so that neighbouring ones don't play alike.
        let rng = seed.wrapping_mul(0x9E37_79B9) | 1;
        Ai { difficulty, side, rng, clock: 0.0, think: 1.0, wants_unit: false }
    }

    fn roll(&mut self, n: u32) -> u32 {
        // xorshift32
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng % n
    }

    pub fn update(&mut self, game: &mut Game, dt: f32) {
        let pace = self.difficulty.pace();
        let me = self.side;
        let before = self.clock;
        self.clock += dt;

        if self.clock >= pace.age_time && game.advance_age(me) {
            self.clock = 0.0;
            return;
        }
        let age = game.player(me).age;

        for (n, build) in TIMETABLE[age].iter().enumerate() {
            let at = if age == 0 && n == 0 { pace.first_turret } else { build.at };
            if before < at && self.clock >= at {
                for &slot in build.clear {
                    game.set_turret(me, slot, None);
                }
                game.set_turret(me, build.slot, Some(build.turret));
            }
        }

        self.think -= dt;
        if self.think <= 0.0 {
            self.think += 1.0;
            self.wants_unit = self.roll(100) < pace.send;
        }
        let queue = game.player(me).queue.len();
        if self.wants_unit && queue == 0 && game.count(me) < pace.army {
            let kinds = if self.clock < SECOND_UNIT {
                1
            } else if self.clock < THIRD_UNIT {
                2
            } else {
                3
            };
            let kind = units_of(age).start + self.roll(kinds) as usize;
            game.reinforce(me, kind);
            self.wants_unit = false;
        }
    }
}

#[cfg(test)]
#[path = "balance.rs"]
mod tests;
