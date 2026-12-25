//! Computer opponents. They play by the same rules and economy as you.

use crate::data::*;
use crate::game::{Action, Game, Side, QUEUE_MAX};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
    Brutal,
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
    /// Enemy health and damage. Hard and Brutal match the original's harder modes.
    pub fn strength(self) -> f32 {
        match self {
            Difficulty::Easy => 0.7,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.3,
            Difficulty::Brutal => 2.0,
        }
    }
    /// Breathing room before the computer's first move.
    fn first_move(self) -> f32 {
        match self {
            Difficulty::Easy => 15.0,
            Difficulty::Normal => 10.0,
            Difficulty::Hard => 10.0,
            Difficulty::Brutal => 14.0,
        }
    }
    fn think_every(self) -> f32 {
        match self {
            Difficulty::Easy => 2.5,
            Difficulty::Normal => 1.2,
            _ => 0.6,
        }
    }
    pub fn new_game(self) -> Game {
        let mut game = Game::default();
        let (supply, gold) = match self {
            Difficulty::Easy => (0.05, 50),
            Difficulty::Normal => (0.11, 100),
            Difficulty::Hard => (0.11, 75),
            Difficulty::Brutal => (0.10, 0),
        };
        let enemy = &mut game.players[1];
        enemy.strength = self.strength();
        enemy.supply = supply;
        enemy.gold = gold;
        game
    }
}

#[derive(Clone, Debug)]
pub struct Ai {
    pub difficulty: Difficulty,
    side: Side,
    wait: f32,
    rng: u32,
    /// Which unit of the age it is saving for.
    plan: usize,
}

impl Ai {
    pub fn new(side: Side, difficulty: Difficulty, seed: u32) -> Self {
        Ai { difficulty, side, wait: difficulty.first_move(), rng: seed | 1, plan: 0 }
    }

    fn roll(&mut self, n: u32) -> u32 {
        // xorshift32
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng % n
    }

    pub fn update(&mut self, game: &mut Game, dt: f32) {
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        self.wait = self.difficulty.think_every();

        let me = self.side;
        game.apply(me, Action::Evolve);
        let foes = game.count(me.other());
        let mine = game.count(me);
        let p = game.player(me).clone();
        let age = p.age;

        if p.special_cooldown <= 0.0 && foes >= if self.difficulty == Difficulty::Easy { 6 } else { 3 } {
            game.apply(me, Action::Special);
        }

        // Spare money goes on defence: the best turret that still leaves an army.
        let reserve = UNITS[units_of(age).start].cost * 6;
        let spare = game.player(me).gold.saturating_sub(reserve);
        let best = (0..3).rev().find(|&n| TURRETS[age * 3 + n].cost <= spare);
        if mine >= 2 {
            if let Some(nth) = best {
                let slots = &game.player(me).turrets[..p.unlocked_slots];
                if let Some(s) = slots.iter().position(Option::is_none) {
                    game.apply(me, Action::Build(s, nth));
                } else if let Some(s) = slots.iter().position(|t| t.is_some_and(|t| t.kind / 3 < age)) {
                    // Swap an outdated turret for a modern one.
                    game.apply(me, Action::Sell(s));
                    game.apply(me, Action::Build(s, nth));
                } else if p.slot_cost().is_some_and(|c| c * 2 <= spare) && self.difficulty != Difficulty::Easy {
                    game.apply(me, Action::UnlockSlot);
                }
            }
        }

        // Keep a few units coming, mixing in the heavy ones when it can afford them.
        let cheap = UNITS[units_of(age).start].cost;
        while game.player(me).queue.len() < QUEUE_MAX.min(2) {
            let gold = game.player(me).gold;
            let outnumbered = foes > mine + 1;
            let choice = if outnumbered && gold < UNITS[units_of(age).start + self.plan].cost {
                0
            } else {
                self.plan
            };
            if gold < cheap || !game.apply(me, Action::Train(choice)) {
                break;
            }
            let options = units_of(age).len() as u32;
            self.plan = match self.roll(10) {
                0..=3 => 0,
                4..=6 => 1,
                7..=8 => 2,
                _ => (options - 1) as usize,
            };
        }
        // A war chest goes on the biggest thing there is, which breaks deadlocks.
        let last = units_of(age).len() - 1;
        let biggest = UNITS[units_of(age).start + last].cost;
        while game.player(me).gold >= biggest.saturating_mul(2) && game.apply(me, Action::Train(last)) {}

        // Don't keep wishing for something far out of reach.
        if game.player(me).gold * 3 < UNITS[units_of(age).start + self.plan.min(units_of(age).len() - 1)].cost {
            self.plan = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::TICK;

    /// A stand-in for a reasonable person: the Normal brain, thinking quickly.
    fn play(d: Difficulty, seed: u32, active: bool) -> (Option<Side>, f32, [usize; 2]) {
        let mut g = d.new_game();
        let mut foe = Ai::new(Side::Enemy, d, seed);
        let mut me = Ai::new(Side::Player, Difficulty::Hard, seed.wrapping_mul(31) + 5);
        me.wait = 1.0;
        while g.winner.is_none() && g.time < 3600.0 {
            if active {
                me.update(&mut g, TICK);
            }
            foe.update(&mut g, TICK);
            g.step(TICK);
            g.events.clear();
        }
        (g.winner, g.time, [g.players[0].age, g.players[1].age])
    }

    #[test]
    fn doing_nothing_loses_on_every_difficulty() {
        for d in Difficulty::ALL {
            assert_eq!(play(d, 7, false).0, Some(Side::Enemy), "{d:?}");
        }
    }

    #[test]
    fn easy_is_winnable() {
        for seed in [1, 7, 99] {
            assert_eq!(play(Difficulty::Easy, seed, true).0, Some(Side::Player), "seed {seed}");
        }
    }

    #[test]
    #[ignore = "prints a balance table"]
    fn balance_report() {
        for d in Difficulty::ALL {
            for seed in [1, 7, 99, 1234, 5555, 31, 77, 808] {
                let (w, t, ages) = play(d, seed, true);
                println!("{d:?} seed {seed}: {w:?} after {:.1} min, ages {ages:?}", t / 60.0);
            }
        }
    }
}
