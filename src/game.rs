//! The game rules. Deterministic, no I/O.

use crate::data::*;

pub const FIELD_W: f32 = 800.0;
pub const BASE_W: f32 = 46.0;
pub const START_GOLD: u32 = 175;
pub const QUEUE_MAX: usize = 5;
pub const UNIT_CAP: usize = 20;
pub const SLOTS: usize = 4;
pub const MAX_LEVEL: u8 = 3;
pub const SPECIAL_COOLDOWN: f32 = 50.0;
/// The first special of a battle is ready at once, as in the original.
pub const SPECIAL_FIRST: f32 = 0.0;
pub const SPECIAL_SPEED: f32 = 260.0;
/// How long a side with nothing at all waits before one free recruit's pay.
pub const BANKRUPT_WAIT: f32 = 10.0;
pub const TICK: f32 = 1.0 / 30.0;
const MELEE_REACH: f32 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Player,
    Enemy,
}

impl Side {
    pub fn index(self) -> usize {
        match self {
            Side::Player => 0,
            Side::Enemy => 1,
        }
    }
    pub fn other(self) -> Side {
        match self {
            Side::Player => Side::Enemy,
            Side::Enemy => Side::Player,
        }
    }
    /// Marching direction along x.
    pub fn dir(self) -> f32 {
        match self {
            Side::Player => 1.0,
            Side::Enemy => -1.0,
        }
    }
}

/// Gold for killing a unit: 1.3 times its price.
pub fn kill_gold(kind: usize) -> u32 {
    (UNITS[kind].cost * 13 + 5) / 10
}

/// XP for the side that made the kill.
pub fn kill_xp(kind: usize) -> u32 {
    kill_gold(kind) * 2
}

/// XP for the side that lost the unit.
pub fn loss_xp(kind: usize) -> u32 {
    (kill_gold(kind) + 1) / 2
}

#[derive(Clone, Copy, Debug)]
pub struct Turret {
    /// Index into `TURRETS`.
    pub kind: usize,
    pub level: u8,
    pub invested: u32,
    pub cooldown: f32,
}

impl Turret {
    pub fn damage(&self) -> f32 {
        TURRETS[self.kind].damage * (1.0 + 0.5 * (self.level - 1) as f32)
    }
    pub fn upgrade_cost(&self) -> Option<u32> {
        (self.level < MAX_LEVEL).then(|| TURRETS[self.kind].cost * 3 / 4)
    }
    pub fn sell_value(&self) -> u32 {
        self.invested / 2
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    Idle,
    Melee,
    Shoot,
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub id: u32,
    /// Index into `UNITS`.
    pub kind: usize,
    pub side: Side,
    /// Centre of the unit.
    pub x: f32,
    pub hp: f32,
    pub max_hp: f32,
    /// What it is doing with its weapon, and how far into that attack it is.
    pub stance: Stance,
    pub attack: f32,
    pub walking: bool,
    swept_by: u32,
    /// Counts down after an attack, for animation.
    pub swing: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub side: Side,
    pub from_x: f32,
    pub to_x: f32,
    /// Slot and kind, when a turret fired it.
    pub turret: Option<(usize, usize)>,
    pub age: f32,
    /// Age of the weapon, for how it looks.
    pub era: usize,
}

pub const SHOT_TIME: f32 = 0.25;

#[derive(Clone, Debug)]
pub struct Player {
    pub gold: u32,
    pub xp: u32,
    pub age: usize,
    pub base_hp: f32,
    pub queue: Vec<usize>,
    pub train_left: f32,
    pub unlocked_slots: usize,
    pub turrets: [Option<Turret>; SLOTS],
    pub special_cooldown: f32,
    /// Scales the health and damage of this side's units (difficulty).
    pub strength: f32,
    pub kills: u32,
    broke_for: f32,
}

impl Player {
    fn new() -> Self {
        Player {
            gold: START_GOLD,
            xp: 0,
            age: 0,
            base_hp: BASE_HP[0],
            queue: Vec::with_capacity(QUEUE_MAX),
            train_left: 0.0,
            unlocked_slots: 1,
            turrets: [None; SLOTS],
            special_cooldown: SPECIAL_FIRST,
            strength: 1.0,
            kills: 0,
            broke_for: 0.0,
        }
    }
    pub fn base_max(&self) -> f32 {
        BASE_HP[self.age]
    }
    /// XP needed for the next age, if there is one.
    pub fn next_age_xp(&self) -> Option<u32> {
        EVOLVE_XP.get(self.age).copied()
    }
    pub fn can_evolve(&self) -> bool {
        self.next_age_xp().is_some_and(|need| self.xp >= need)
    }
    pub fn slot_cost(&self) -> Option<u32> {
        SLOT_COST.get(self.unlocked_slots - 1).copied()
    }
}

/// A special attack sweeping the field.
#[derive(Clone, Copy, Debug)]
pub struct Sweep {
    pub side: Side,
    pub era: usize,
    pub x: f32,
    /// Marks who it has already hit.
    id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Trained(Side),
    Melee,
    Sling,
    TurretFired,
    Died(Side),
    BaseHit(Side),
    Special,
    Built,
    Sold,
    Evolved(Side),
    GameOver(Side),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Nth unit of the current age.
    Train(usize),
    UnlockSlot,
    /// Slot, then nth turret of the current age.
    Build(usize, usize),
    Upgrade(usize),
    Sell(usize),
    Special,
    Evolve,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub players: [Player; 2],
    pub units: Vec<Unit>,
    pub shots: Vec<Shot>,
    pub sweeps: Vec<Sweep>,
    pub events: Vec<Event>,
    pub winner: Option<Side>,
    pub time: f32,
    next_id: u32,
}

/// The x coordinate of the wall a side's enemies attack.
pub fn base_front(side: Side) -> f32 {
    match side {
        Side::Player => BASE_W,
        Side::Enemy => FIELD_W - BASE_W,
    }
}

impl Default for Game {
    fn default() -> Self {
        Game {
            players: [Player::new(), Player::new()],
            units: Vec::with_capacity(UNIT_CAP * 2),
            shots: Vec::with_capacity(64),
            sweeps: Vec::with_capacity(2),
            events: Vec::with_capacity(32),
            winner: None,
            time: 0.0,
            next_id: 1,
        }
    }
}

impl Game {
    pub fn player(&self, side: Side) -> &Player {
        &self.players[side.index()]
    }

    pub fn count(&self, side: Side) -> usize {
        self.units.iter().filter(|u| u.side == side).count()
    }

    fn spend(&mut self, side: Side, cost: u32) -> bool {
        let p = &mut self.players[side.index()];
        if p.gold < cost {
            return false;
        }
        p.gold -= cost;
        true
    }

    /// Apply a command. Returns false, changing nothing, if it isn't allowed.
    pub fn apply(&mut self, side: Side, action: Action) -> bool {
        if self.winner.is_some() {
            return false;
        }
        let i = side.index();
        let age = self.players[i].age;
        match action {
            Action::Train(nth) => {
                let kind = units_of(age).start + nth;
                if !units_of(age).contains(&kind)
                    || self.players[i].queue.len() >= QUEUE_MAX
                    || !self.spend(side, UNITS[kind].cost)
                {
                    return false;
                }
                if self.players[i].queue.is_empty() {
                    self.players[i].train_left = UNITS[kind].train;
                }
                self.players[i].queue.push(kind);
                true
            }
            Action::UnlockSlot => {
                let Some(cost) = self.players[i].slot_cost() else {
                    return false;
                };
                if !self.spend(side, cost) {
                    return false;
                }
                self.players[i].unlocked_slots += 1;
                self.events.push(Event::Built);
                true
            }
            Action::Build(slot, nth) => {
                let kind = age * 3 + nth;
                if nth >= 3
                    || slot >= self.players[i].unlocked_slots
                    || self.players[i].turrets[slot].is_some()
                    || !self.spend(side, TURRETS[kind].cost)
                {
                    return false;
                }
                self.players[i].turrets[slot] =
                    Some(Turret { kind, level: 1, invested: TURRETS[kind].cost, cooldown: 0.5 });
                self.events.push(Event::Built);
                true
            }
            Action::Upgrade(slot) => {
                let Some(Some(t)) = self.players[i].turrets.get(slot).copied() else {
                    return false;
                };
                let Some(cost) = t.upgrade_cost() else {
                    return false;
                };
                if !self.spend(side, cost) {
                    return false;
                }
                let t = self.players[i].turrets[slot].as_mut().expect("checked above");
                t.level += 1;
                t.invested += cost;
                self.events.push(Event::Built);
                true
            }
            Action::Sell(slot) => {
                let Some(t) = self.players[i].turrets.get_mut(slot).and_then(Option::take) else {
                    return false;
                };
                self.players[i].gold += t.sell_value();
                self.events.push(Event::Sold);
                true
            }
            Action::Evolve => {
                let p = &mut self.players[i];
                if !p.can_evolve() {
                    return false;
                }
                self.advance_age(side)
            }
            Action::Special => {
                if self.players[i].special_cooldown > 0.0 {
                    return false;
                }
                self.players[i].special_cooldown = SPECIAL_COOLDOWN;
                if SPECIALS[age].damage == 0.0 {
                    for u in self.units.iter_mut().filter(|u| u.side == side) {
                        u.hp = u.max_hp;
                    }
                }
                let id = self.next_id;
                self.next_id += 1;
                self.sweeps.push(Sweep { side, era: age, x: base_front(side), id });
                self.events.push(Event::Special);
                true
            }
        }
    }

    /// Move to the next age without paying XP (the computer's script does).
    pub fn advance_age(&mut self, side: Side) -> bool {
        let p = &mut self.players[side.index()];
        if p.age + 1 >= AGES {
            return false;
        }
        // The base grows; damage already taken stays taken.
        p.base_hp += BASE_HP[p.age + 1] - BASE_HP[p.age];
        p.age += 1;
        self.events.push(Event::Evolved(side));
        true
    }

    /// Queue a unit for free (the computer's script).
    pub fn reinforce(&mut self, side: Side, kind: usize) {
        let p = &mut self.players[side.index()];
        if p.queue.is_empty() {
            p.train_left = UNITS[kind].train;
        }
        p.queue.push(kind);
    }

    /// Put a turret in an empty slot for free, or clear the slot.
    pub fn set_turret(&mut self, side: Side, slot: usize, kind: Option<usize>) {
        let p = &mut self.players[side.index()];
        let Some(kind) = kind else {
            p.turrets[slot] = None;
            return;
        };
        p.unlocked_slots = p.unlocked_slots.max(slot + 1);
        if p.turrets[slot].is_none() {
            p.turrets[slot] = Some(Turret { kind, level: 1, invested: TURRETS[kind].cost, cooldown: 0.5 });
        }
    }

    /// Put a unit on the field directly (training uses this; so do tests).
    pub fn spawn(&mut self, side: Side, kind: usize) -> u32 {
        let d = &UNITS[kind];
        let id = self.next_id;
        self.next_id += 1;
        let hp = d.hp * self.players[side.index()].strength;
        self.units.push(Unit {
            id,
            kind,
            side,
            x: base_front(side) - side.dir() * d.width() / 2.0,
            hp,
            max_hp: hp,
            stance: Stance::Idle,
            attack: 0.0,
            walking: false,
            swept_by: 0,
            swing: 0.0,
        });
        id
    }

    pub fn step(&mut self, dt: f32) {
        if self.winner.is_some() {
            return;
        }
        self.time += dt;
        self.upkeep(dt);
        self.training(dt);
        self.fight(dt);
        self.turrets(dt);
        self.sweep(dt);
        self.shots.retain_mut(|s| {
            s.age += dt;
            s.age < SHOT_TIME
        });
        self.bury();
        for side in [Side::Player, Side::Enemy] {
            if self.players[side.index()].base_hp <= 0.0 && self.winner.is_none() {
                self.players[side.index()].base_hp = 0.0;
                self.winner = Some(side.other());
                self.events.push(Event::GameOver(side.other()));
            }
        }
    }

    /// Gold only comes from kills. The one exception stops a dead stalemate: a
    /// side with no army, no turret and not enough for its cheapest unit is
    /// given just that much after a wait.
    fn upkeep(&mut self, dt: f32) {
        for side in [Side::Player, Side::Enemy] {
            let army = self.count(side);
            let p = &mut self.players[side.index()];
            p.special_cooldown = (p.special_cooldown - dt).max(0.0);
            let cheapest = UNITS[units_of(p.age).start].cost;
            let broke = army == 0
                && p.queue.is_empty()
                && p.turrets.iter().all(Option::is_none)
                && p.gold < cheapest;
            p.broke_for = if broke { p.broke_for + dt } else { 0.0 };
            if p.broke_for >= BANKRUPT_WAIT {
                p.gold = cheapest;
                p.broke_for = 0.0;
            }
        }
    }

    fn training(&mut self, dt: f32) {
        for side in [Side::Player, Side::Enemy] {
            let i = side.index();
            if self.players[i].queue.is_empty() {
                continue;
            }
            self.players[i].train_left -= dt;
            if self.players[i].train_left > 0.0 {
                continue;
            }
            let kind = self.players[i].queue[0];
            // Wait while the field is full or the gate is blocked.
            let width = UNITS[kind].width();
            let x = base_front(side) - side.dir() * width / 2.0;
            let blocked = self.units.iter().any(|u| {
                u.side == side && (u.x - x).abs() < (UNITS[u.kind].width() + width) / 2.0
            });
            if blocked || self.count(side) >= UNIT_CAP {
                self.players[i].train_left = 0.0;
                continue;
            }
            self.players[i].queue.remove(0);
            if let Some(&next) = self.players[i].queue.first() {
                self.players[i].train_left = UNITS[next].train;
            }
            self.spawn(side, kind);
            self.events.push(Event::Trained(side));
        }
    }

    fn fight(&mut self, dt: f32) {
        // Damage lands after everyone has chosen, so neither side strikes first.
        let mut unit_hits: Vec<(u32, f32)> = Vec::new();
        let mut base_hits = [0.0f32; 2];
        let before = self.units.clone();
        for i in 0..self.units.len() {
            let me = before[i];
            let d = &UNITS[me.kind];
            let width = d.width();
            let dir = me.side.dir();

            let mut target: Option<(u32, f32, f32)> = None;
            let mut room = f32::MAX;
            for other in &before {
                if other.id == me.id {
                    continue;
                }
                let gap = (other.x - me.x) * dir - (width + UNITS[other.kind].width()) / 2.0;
                if other.side != me.side {
                    if target.is_none_or(|t| gap < t.1) {
                        target = Some((other.id, gap, other.x));
                    }
                    room = room.min(gap);
                } else if (other.x - me.x) * dir > 0.0 {
                    room = room.min(gap - 1.0);
                }
            }
            let base_gap = (base_front(me.side.other()) - (me.x + dir * width / 2.0)) * dir;
            room = room.min(base_gap);

            // Fight what is ahead: the nearest enemy, or else their wall.
            let gap = target.map_or(base_gap, |t| t.1);
            let stance = if gap <= MELEE_REACH {
                Stance::Melee
            } else if d.ranged > 0.0 && gap <= d.range {
                Stance::Shoot
            } else {
                Stance::Idle
            };
            // Shooters keep advancing while they shoot, until something is in the way.
            let step = (UNIT_SPEED * dt).min(room.max(0.0));

            let u = &mut self.units[i];
            u.x += dir * step;
            u.walking = step > 0.01;
            u.swing = (u.swing - dt).max(0.0);
            if u.stance != stance {
                u.stance = stance;
                u.attack = 0.0;
            }
            let (length, blows) = match stance {
                Stance::Idle => continue,
                Stance::Melee => d.swing,
                Stance::Shoot => {
                    let (len, at) = if u.walking { d.walk_shot } else { d.shot };
                    (len, [at, 0.0])
                }
            };
            let before_t = u.attack;
            u.attack += dt;
            let landed = blows.iter().filter(|&&at| at > 0.0 && before_t < at && u.attack >= at).count();
            if u.attack >= length {
                u.attack -= length;
            }
            if landed == 0 {
                continue;
            }
            u.swing = 0.2;
            let shooting = stance == Stance::Shoot;
            let power = if shooting { d.ranged } else { d.melee };
            let damage = power * landed as f32 * self.players[me.side.index()].strength;
            let to_x = match target {
                Some((id, _, x)) => {
                    unit_hits.push((id, damage));
                    x
                }
                None => {
                    base_hits[me.side.other().index()] += damage;
                    base_front(me.side.other())
                }
            };
            if shooting {
                let era = age_of_unit(me.kind);
                self.shots.push(Shot { side: me.side, from_x: me.x, to_x, turret: None, age: 0.0, era });
                self.events.push(Event::Sling);
            } else {
                self.events.push(Event::Melee);
            }
        }
        for (id, dmg) in unit_hits {
            if let Some(u) = self.units.iter_mut().find(|u| u.id == id) {
                u.hp -= dmg;
            }
        }
        for side in [Side::Player, Side::Enemy] {
            if base_hits[side.index()] > 0.0 {
                self.players[side.index()].base_hp -= base_hits[side.index()];
                self.events.push(Event::BaseHit(side));
            }
        }
    }

    fn turrets(&mut self, dt: f32) {
        for side in [Side::Player, Side::Enemy] {
            for slot in 0..SLOTS {
                let Some(t) = self.players[side.index()].turrets[slot].as_mut() else {
                    continue;
                };
                t.cooldown = (t.cooldown - dt).max(0.0);
                if t.cooldown > 0.0 {
                    continue;
                }
                let t = *t;
                let def = &TURRETS[t.kind];
                let wall = base_front(side);
                // Aim at whoever is closest to our wall.
                let target = self
                    .units
                    .iter()
                    .filter(|u| u.side != side && u.hp > 0.0 && (u.x - wall).abs() <= def.range)
                    .min_by(|a, b| (a.x - wall).abs().total_cmp(&(b.x - wall).abs()))
                    .map(|u| (u.id, u.x));
                let Some((id, x)) = target else {
                    continue;
                };
                for u in self.units.iter_mut().filter(|u| u.side != side) {
                    if u.id == id || (def.splash > 0.0 && (u.x - x).abs() <= def.splash) {
                        u.hp -= t.damage();
                    }
                }
                if let Some(t) = self.players[side.index()].turrets[slot].as_mut() {
                    t.cooldown = def.cooldown;
                }
                self.shots.push(Shot {
                    side,
                    from_x: wall,
                    to_x: x,
                    turret: Some((slot, t.kind)),
                    age: 0.0,
                    era: t.kind / 3,
                });
                self.events.push(Event::TurretFired);
            }
        }
    }

    fn sweep(&mut self, dt: f32) {
        for s in &mut self.sweeps {
            let new_x = s.x + s.side.dir() * SPECIAL_SPEED * dt;
            let damage = SPECIALS[s.era].damage;
            for u in self.units.iter_mut().filter(|u| u.side != s.side) {
                // Anyone the front has reached, once each, however they moved.
                if u.swept_by != s.id && (u.x - new_x) * s.side.dir() < 0.0 {
                    u.swept_by = s.id;
                    u.hp -= damage;
                }
            }
            s.x = new_x;
        }
        self.sweeps.retain(|s| s.x > 0.0 && s.x < FIELD_W);
    }

    fn bury(&mut self) {
        let mut i = 0;
        while i < self.units.len() {
            let u = self.units[i];
            if u.hp > 0.0 {
                i += 1;
                continue;
            }
            let killer = &mut self.players[u.side.other().index()];
            killer.gold = killer.gold.saturating_add(kill_gold(u.kind));
            killer.xp = killer.xp.saturating_add(kill_xp(u.kind));
            killer.kills += 1;
            let owner = &mut self.players[u.side.index()];
            owner.xp = owner.xp.saturating_add(loss_xp(u.kind));
            self.events.push(Event::Died(u.side));
            self.units.remove(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Side = Side::Player;
    const E: Side = Side::Enemy;

    fn run(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / TICK) as usize {
            g.step(TICK);
        }
    }

    #[test]
    fn gold_only_comes_from_kills() {
        let mut g = Game::default();
        run(&mut g, 120.0);
        assert_eq!(g.players[0].gold, START_GOLD);
    }

    #[test]
    fn kills_pay_one_point_three_times_the_price() {
        assert_eq!([kill_gold(0), kill_gold(1), kill_gold(2), kill_gold(4)], [20, 33, 130, 98]);
        let mut g = Game::default();
        g.spawn(E, 2);
        g.units[0].hp = 0.0;
        g.step(TICK);
        assert_eq!(g.players[0].gold, START_GOLD + 130);
        assert_eq!(g.players[0].xp, 260);
        assert_eq!(g.players[1].xp, 65, "the loser learns a little too");
    }

    #[test]
    fn a_completely_broke_side_can_recover() {
        let mut g = Game::default();
        g.players[0].gold = 3;
        run(&mut g, BANKRUPT_WAIT - 1.0);
        assert_eq!(g.players[0].gold, 3);
        run(&mut g, 2.0);
        assert_eq!(g.players[0].gold, 15);
        g.players[0].gold = 3;
        g.spawn(P, 0);
        run(&mut g, BANKRUPT_WAIT + 1.0);
        assert_eq!(g.players[0].gold, 3, "not while there is still an army");
    }

    #[test]
    fn training_costs_gold_and_takes_time() {
        let mut g = Game::default();
        assert!(g.apply(P, Action::Train(0)));
        assert_eq!(g.players[0].gold, START_GOLD - 15);
        assert!(g.units.is_empty());
        run(&mut g, 1.1);
        assert_eq!(g.count(P), 1);
    }

    #[test]
    fn cannot_overspend_or_overfill_or_train_another_age() {
        let mut g = Game::default();
        g.players[0].gold = 10;
        assert!(!g.apply(P, Action::Train(0)));
        g.players[0].gold = 1000;
        assert!(!g.apply(P, Action::Train(3)));
        for _ in 0..QUEUE_MAX {
            assert!(g.apply(P, Action::Train(0)));
        }
        assert!(!g.apply(P, Action::Train(0)));
    }

    #[test]
    fn evolving_needs_xp_and_grows_the_base() {
        let mut g = Game::default();
        g.players[0].xp = 3_999;
        assert!(!g.apply(P, Action::Evolve));
        g.players[0].xp = 4_000;
        g.players[0].base_hp = 400.0;
        assert!(g.apply(P, Action::Evolve));
        assert_eq!((g.players[0].age, g.players[0].base_hp), (1, 1000.0));
        g.players[0].gold = 500;
        assert!(g.apply(P, Action::Train(2)));
        assert_eq!(g.players[0].queue, [5]);
    }

    #[test]
    fn every_age_can_be_reached_and_the_last_has_four_units() {
        let mut g = Game::default();
        g.players[0].xp = 200_000;
        for _ in 0..4 {
            assert!(g.apply(P, Action::Evolve));
        }
        assert!(!g.apply(P, Action::Evolve));
        g.players[0].gold = 200_000;
        assert!(g.apply(P, Action::Train(3)));
        for nth in 0..3 {
            g.players[0].turrets[0] = None;
            g.players[0].gold = 200_000;
            assert!(g.apply(P, Action::Build(0, nth)));
        }
    }

    #[test]
    fn equal_units_meet_and_neither_side_is_favoured() {
        let mut g = Game::default();
        g.spawn(P, 0);
        g.spawn(E, 0);
        run(&mut g, 40.0);
        assert!(g.units.is_empty(), "both should die together: {:?}", g.units);
    }

    #[test]
    fn ranged_units_shoot_from_behind_a_friend() {
        let mut g = Game::default();
        g.spawn(P, 2);
        g.spawn(P, 1);
        g.spawn(E, 2);
        g.units[0].x = 400.0;
        g.units[1].x = 375.0;
        g.units[2].x = 424.0;
        run(&mut g, 1.0);
        assert_eq!(g.units[2].max_hp - g.units[2].hp, 40.0 + 8.0);
    }

    #[test]
    fn friends_queue_instead_of_overlapping() {
        let mut g = Game::default();
        g.spawn(P, 2);
        run(&mut g, 3.0);
        g.spawn(P, 0);
        run(&mut g, 60.0);
        let (a, b) = (g.units[0], g.units[1]);
        assert!(a.x - b.x >= (UNITS[a.kind].width() + UNITS[b.kind].width()) / 2.0 - 0.01);
    }

    #[test]
    fn a_blow_takes_time_to_land_and_two_blow_attacks_hit_twice() {
        let mut g = Game::default();
        g.spawn(P, 3);
        g.spawn(E, 2);
        g.units[0].x = 400.0;
        g.units[1].x = 421.0;
        run(&mut g, 0.7);
        assert_eq!(g.units[1].hp, 160.0, "still winding up");
        run(&mut g, 0.3);
        assert_eq!(g.units[1].hp, 160.0 - 35.0);
        run(&mut g, 1.1);
        assert_eq!(g.units[1].hp, 160.0 - 70.0);
    }

    #[test]
    fn destroying_the_base_wins() {
        let mut g = Game::default();
        g.players[1].base_hp = 5.0;
        g.spawn(P, 0);
        run(&mut g, 30.0);
        assert_eq!(g.winner, Some(P));
        assert!(!g.apply(P, Action::Train(0)));
    }

    #[test]
    fn turret_slots_build_upgrade_sell() {
        let mut g = Game::default();
        g.players[0].gold = 1000;
        assert!(!g.apply(P, Action::Build(1, 0)), "slot locked");
        assert!(g.apply(P, Action::Build(0, 0)));
        assert!(!g.apply(P, Action::Build(0, 1)), "occupied");
        assert!(g.apply(P, Action::Upgrade(0)));
        assert!(g.apply(P, Action::Upgrade(0)));
        assert!(!g.apply(P, Action::Upgrade(0)), "max level");
        let gold = g.players[0].gold;
        assert!(g.apply(P, Action::Sell(0)));
        assert_eq!(g.players[0].gold, gold + 125);
        for price in [1_000, 3_000, 7_500] {
            g.players[0].gold = price;
            assert!(g.apply(P, Action::UnlockSlot));
            assert_eq!(g.players[0].gold, 0);
        }
        assert!(!g.apply(P, Action::UnlockSlot));
        assert!(!g.apply(P, Action::Build(9, 0)));
        assert!(!g.apply(P, Action::Sell(9)));
    }

    #[test]
    fn turrets_shoot_enemies_in_range() {
        let mut g = Game::default();
        assert!(g.apply(P, Action::Build(0, 0)));
        g.spawn(E, 2);
        g.units[0].x = base_front(P) + 100.0;
        run(&mut g, 1.0);
        assert!(g.units[0].hp < UNITS[2].hp);
    }

    #[test]
    fn special_hits_enemies_once_and_never_the_base() {
        let mut g = Game::default();
                g.spawn(E, 2);
        g.spawn(P, 0);
        g.units[0].x = 450.0;
        assert!(g.apply(P, Action::Special));
        assert!(!g.apply(P, Action::Special));
        run(&mut g, 3.5);
        let enemy = g.units.iter().find(|u| u.side == E).unwrap();
        assert_eq!(enemy.hp, UNITS[2].hp - SPECIALS[0].damage);
        assert_eq!(g.players[1].base_hp, BASE_HP[0]);
        assert!(g.sweeps.is_empty());
    }

    #[test]
    fn powder_age_special_heals_your_army() {
        let mut g = Game::default();
        g.players[0].age = 2;
        g.players[0].special_cooldown = 0.0;
        g.spawn(P, 6);
        g.units[0].hp = 1.0;
        assert!(g.apply(P, Action::Special));
        assert_eq!(g.units[0].hp, g.units[0].max_hp);
    }
}
