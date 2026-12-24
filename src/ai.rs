//! Computer opponents. They play by the same rules, through the same actions.

use crate::game::{Action, Game, Side, TurretKind, UnitKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Normal => "NORMAL",
            Difficulty::Hard => "HARD",
        }
    }
    /// A fresh battle against this opponent.
    pub fn new_game(self) -> Game {
        let mut game = Game::new(self.income_mult());
        game.players[1].strength = match self {
            Difficulty::Easy => 0.85,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.4,
        };
        game
    }
    pub fn income_mult(self) -> f32 {
        match self {
            Difficulty::Easy => 0.7,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.8,
        }
    }
    fn think_every(self) -> f32 {
        match self {
            Difficulty::Easy => 2.5,
            Difficulty::Normal => 2.0,
            Difficulty::Hard => 0.8,
        }
    }
    fn turret_limit(self) -> usize {
        match self {
            Difficulty::Easy => 0,
            Difficulty::Normal => 1,
            Difficulty::Hard => 2,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ai {
    pub difficulty: Difficulty,
    side: Side,
    wait: f32,
    rng: u32,
    plan: UnitKind,
}

impl Ai {
    pub fn new(side: Side, difficulty: Difficulty, seed: u32) -> Self {
        Ai { difficulty, side, wait: 2.0, rng: seed | 1, plan: UnitKind::Clubber }
    }

    fn roll(&mut self, n: u32) -> u32 {
        // xorshift32
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng % n
    }

    fn pick(&mut self) -> UnitKind {
        if self.difficulty == Difficulty::Hard {
            return match self.roll(10) {
                0..=2 => UnitKind::Clubber,
                3..=5 => UnitKind::Slinger,
                _ => UnitKind::Mossback,
            };
        }
        match self.roll(10) {
            0..=4 => UnitKind::Clubber,
            5..=7 => UnitKind::Slinger,
            _ if self.difficulty != Difficulty::Easy => UnitKind::Mossback,
            _ => UnitKind::Clubber,
        }
    }

    pub fn update(&mut self, game: &mut Game, dt: f32) {
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        self.wait = self.difficulty.think_every();

        let me = self.side;
        let foes = game.count(me.other());
        let mine = game.count(me);
        let p = game.player(me);
        let slots = p.unlocked_slots;
        let gold = p.gold;

        let charge = match self.difficulty {
            Difficulty::Easy => false,
            Difficulty::Normal => foes >= 4,
            Difficulty::Hard => true,
        };
        if charge && p.special_cooldown <= 0.0 {
            game.apply(me, Action::Special);
        }

        // Only invest in defences once there is an army in front of them.
        let built = game.player(me).turrets.iter().flatten().count();
        if built < self.difficulty.turret_limit() && mine >= 3 {
            if let Some(slot) = (0..slots).find(|&s| game.player(me).turrets[s].is_none()) {
                let kind = if self.difficulty == Difficulty::Hard && built == 1 {
                    TurretKind::TarPot
                } else {
                    TurretKind::Pebbler
                };
                if game.apply(me, Action::Build(slot, kind)) {
                    return;
                }
            } else if gold > 250.0 {
                game.apply(me, Action::UnlockSlot);
            }
        }
        if self.difficulty == Difficulty::Hard && gold > 300.0 {
            for slot in 0..slots {
                if game.apply(me, Action::Upgrade(slot)) {
                    break;
                }
            }
        }

        // Save up for the planned unit, unless we are being overrun.
        let desperate = match self.difficulty {
            Difficulty::Easy => false,
            Difficulty::Normal => foes > mine + 1,
            Difficulty::Hard => mine < 2 && foes > 3,
        };
        let want = if desperate {
            UnitKind::Clubber
        } else {
            self.plan
        };
        if game.player(me).queue.len() < 2 && game.apply(me, Action::Train(want)) {
            self.plan = self.pick();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::TICK;

    /// A simple stand-in for a person: a turret, then a steady mixed army.
    fn scripted_player(g: &mut Game) {
        if g.players[0].special_cooldown <= 0.0 && g.count(Side::Enemy) >= 3 {
            g.apply(Side::Player, Action::Special);
        }
        if g.count(Side::Player) >= 3 {
            g.apply(Side::Player, Action::Build(0, TurretKind::Pebbler));
        }
        if g.players[0].queue.len() < 2 {
            let melee = g.units.iter().filter(|u| u.side == Side::Player && u.kind != UnitKind::Slinger).count();
            let kind = if g.players[0].gold >= 100.0 {
                UnitKind::Mossback
            } else if melee >= 2 {
                UnitKind::Slinger
            } else {
                UnitKind::Clubber
            };
            g.apply(Side::Player, Action::Train(kind));
        }
    }

    fn play(d: Difficulty, seed: u32, active: bool) -> (Option<Side>, f32) {
        let mut g = d.new_game();
        let mut ai = Ai::new(Side::Enemy, d, seed);
        while g.winner.is_none() && g.time < 1200.0 {
            if active {
                scripted_player(&mut g);
            }
            ai.update(&mut g, TICK);
            g.step(TICK);
            g.events.clear();
        }
        if std::env::var("DIAG").is_ok() {
            let p = &g.players;
            println!("hp {:.0}/{:.0} gold {:.0}/{:.0} units {}/{} kills {}/{}", p[0].base_hp, p[1].base_hp, p[0].gold, p[1].gold, g.count(Side::Player), g.count(Side::Enemy), p[0].kills, p[1].kills);
        }
        (g.winner, g.time)
    }

    #[test]
    fn doing_nothing_loses_on_every_difficulty() {
        for d in Difficulty::ALL {
            assert_eq!(play(d, 7, false).0, Some(Side::Enemy), "{d:?}");
        }
    }

    #[test]
    fn easy_and_normal_are_winnable() {
        for d in [Difficulty::Easy, Difficulty::Normal] {
            for seed in [1, 7, 99] {
                assert_eq!(play(d, seed, true).0, Some(Side::Player), "{d:?} seed {seed}");
            }
        }
    }

    #[test]
    #[ignore = "prints a balance table"]
    fn balance_report() {
        for d in Difficulty::ALL {
            for seed in [1, 7, 99, 1234, 5555] {
                let (w, t) = play(d, seed, true);
                println!("{d:?} seed {seed}: {w:?} after {t:.0}s");
            }
        }
    }
}
