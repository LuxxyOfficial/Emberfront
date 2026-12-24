//! The game rules. Deterministic, no I/O.

pub const FIELD_W: f32 = 480.0;
pub const BASE_W: f32 = 46.0;
pub const BASE_HP: f32 = 500.0;
pub const START_GOLD: f32 = 175.0;
pub const INCOME: f32 = 3.0;
pub const QUEUE_MAX: usize = 5;
pub const UNIT_CAP: usize = 20;
pub const SLOTS: usize = 3;
pub const MAX_LEVEL: u8 = 3;
pub const SPECIAL_COOLDOWN: f32 = 45.0;
pub const SPECIAL_FIRST: f32 = 20.0;
pub const SPECIAL_DAMAGE: f32 = 65.0;
pub const SPECIAL_BASE_DAMAGE: f32 = 30.0;
pub const SPECIAL_SPEED: f32 = 220.0;
pub const TICK: f32 = 1.0 / 30.0;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Clubber,
    Slinger,
    Mossback,
}

pub struct UnitStats {
    pub name: &'static str,
    pub cost: f32,
    pub hp: f32,
    pub damage: f32,
    pub range: f32,
    pub cooldown: f32,
    pub speed: f32,
    pub train: f32,
    pub width: f32,
}

impl UnitKind {
    pub const ALL: [UnitKind; 3] = [UnitKind::Clubber, UnitKind::Slinger, UnitKind::Mossback];

    pub fn stats(self) -> &'static UnitStats {
        match self {
            UnitKind::Clubber => &UnitStats {
                name: "CLUBBER", cost: 15.0, hp: 70.0, damage: 11.0, range: 4.0,
                cooldown: 1.0, speed: 22.0, train: 1.5, width: 10.0,
            },
            UnitKind::Slinger => &UnitStats {
                name: "SLINGER", cost: 25.0, hp: 45.0, damage: 9.0, range: 60.0,
                cooldown: 1.3, speed: 20.0, train: 2.0, width: 10.0,
            },
            UnitKind::Mossback => &UnitStats {
                name: "MOSSBACK", cost: 100.0, hp: 320.0, damage: 30.0, range: 6.0,
                cooldown: 1.5, speed: 16.0, train: 4.0, width: 24.0,
            },
        }
    }
    pub fn kill_gold(self) -> f32 {
        (self.stats().cost * 0.8).round()
    }
    pub fn kill_xp(self) -> u32 {
        (self.stats().cost * 2.0) as u32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurretKind {
    Pebbler,
    TarPot,
}

pub struct TurretStats {
    pub name: &'static str,
    pub cost: f32,
    pub damage: f32,
    pub range: f32,
    pub cooldown: f32,
    pub splash: f32,
}

impl TurretKind {
    pub const ALL: [TurretKind; 2] = [TurretKind::Pebbler, TurretKind::TarPot];

    pub fn stats(self) -> &'static TurretStats {
        match self {
            TurretKind::Pebbler => &TurretStats {
                name: "PEBBLER", cost: 100.0, damage: 6.0, range: 100.0, cooldown: 0.9, splash: 0.0,
            },
            TurretKind::TarPot => &TurretStats {
                name: "TAR POT", cost: 200.0, damage: 18.0, range: 80.0, cooldown: 2.2, splash: 20.0,
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Turret {
    pub kind: TurretKind,
    pub level: u8,
    pub invested: f32,
    pub cooldown: f32,
}

impl Turret {
    pub fn damage(&self) -> f32 {
        self.kind.stats().damage * (1.0 + 0.5 * (self.level - 1) as f32)
    }
    pub fn upgrade_cost(&self) -> Option<f32> {
        (self.level < MAX_LEVEL).then(|| (self.kind.stats().cost * 0.75).round())
    }
    pub fn sell_value(&self) -> f32 {
        (self.invested * 0.5).floor()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub id: u32,
    pub kind: UnitKind,
    pub side: Side,
    /// Centre of the unit.
    pub x: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub cooldown: f32,
    pub walking: bool,
    /// Counts down after an attack, for animation.
    pub swing: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub from_x: f32,
    pub to_x: f32,
    pub from_turret: Option<usize>,
    pub age: f32,
    pub tar: bool,
}

pub const SHOT_TIME: f32 = 0.25;

#[derive(Clone, Debug)]
pub struct Player {
    pub gold: f32,
    pub xp: u32,
    pub base_hp: f32,
    pub queue: Vec<UnitKind>,
    pub train_left: f32,
    pub unlocked_slots: usize,
    pub turrets: [Option<Turret>; SLOTS],
    pub special_cooldown: f32,
    pub income_mult: f32,
    /// Scales the health and damage of this side's units (difficulty).
    pub strength: f32,
    pub kills: u32,
}

impl Player {
    fn new(income_mult: f32) -> Self {
        Player {
            gold: START_GOLD,
            xp: 0,
            base_hp: BASE_HP,
            queue: Vec::with_capacity(QUEUE_MAX),
            train_left: 0.0,
            unlocked_slots: 1,
            turrets: [None; SLOTS],
            special_cooldown: SPECIAL_FIRST,
            income_mult,
            strength: 1.0,
            kills: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stampede {
    pub side: Side,
    pub x: f32,
    hit_before: f32,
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
    GameOver(Side),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Train(UnitKind),
    UnlockSlot,
    Build(usize, TurretKind),
    Upgrade(usize),
    Sell(usize),
    Special,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub players: [Player; 2],
    pub units: Vec<Unit>,
    pub shots: Vec<Shot>,
    pub stampedes: Vec<Stampede>,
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

pub fn slot_unlock_cost(unlocked: usize) -> Option<f32> {
    match unlocked {
        1 => Some(150.0),
        2 => Some(300.0),
        _ => None,
    }
}

impl Game {
    pub fn new(enemy_income_mult: f32) -> Self {
        Game {
            players: [Player::new(1.0), Player::new(enemy_income_mult)],
            units: Vec::with_capacity(UNIT_CAP * 2),
            shots: Vec::with_capacity(64),
            stampedes: Vec::with_capacity(2),
            events: Vec::with_capacity(32),
            winner: None,
            time: 0.0,
            next_id: 1,
        }
    }

    pub fn player(&self, side: Side) -> &Player {
        &self.players[side.index()]
    }

    pub fn count(&self, side: Side) -> usize {
        self.units.iter().filter(|u| u.side == side).count()
    }

    fn spend(&mut self, side: Side, cost: f32) -> bool {
        let p = &mut self.players[side.index()];
        if p.gold + 0.001 < cost {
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
        match action {
            Action::Train(kind) => {
                if self.players[i].queue.len() >= QUEUE_MAX || !self.spend(side, kind.stats().cost) {
                    return false;
                }
                if self.players[i].queue.is_empty() {
                    self.players[i].train_left = kind.stats().train;
                }
                self.players[i].queue.push(kind);
                true
            }
            Action::UnlockSlot => {
                let Some(cost) = slot_unlock_cost(self.players[i].unlocked_slots) else {
                    return false;
                };
                if !self.spend(side, cost) {
                    return false;
                }
                self.players[i].unlocked_slots += 1;
                self.events.push(Event::Built);
                true
            }
            Action::Build(slot, kind) => {
                let cost = kind.stats().cost;
                if slot >= self.players[i].unlocked_slots
                    || self.players[i].turrets[slot].is_some()
                    || !self.spend(side, cost)
                {
                    return false;
                }
                self.players[i].turrets[slot] =
                    Some(Turret { kind, level: 1, invested: cost, cooldown: 0.5 });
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
            Action::Special => {
                if self.players[i].special_cooldown > 0.0 {
                    return false;
                }
                self.players[i].special_cooldown = SPECIAL_COOLDOWN;
                let x = base_front(side);
                self.stampedes.push(Stampede { side, x, hit_before: x });
                self.events.push(Event::Special);
                true
            }
        }
    }

    /// Put a unit on the field directly (training uses this; so do tests).
    pub fn spawn(&mut self, side: Side, kind: UnitKind) -> u32 {
        let s = kind.stats();
        let id = self.next_id;
        self.next_id += 1;
        let hp = s.hp * self.players[side.index()].strength;
        self.units.push(Unit {
            id,
            kind,
            side,
            x: base_front(side) - side.dir() * s.width / 2.0,
            hp,
            max_hp: hp,
            cooldown: 0.0,
            walking: false,
            swing: 0.0,
        });
        id
    }

    pub fn step(&mut self, dt: f32) {
        if self.winner.is_some() {
            return;
        }
        self.time += dt;
        self.economy(dt);
        self.training(dt);
        self.fight(dt);
        self.turrets(dt);
        self.stampede(dt);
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

    fn economy(&mut self, dt: f32) {
        for p in &mut self.players {
            p.gold += INCOME * p.income_mult * dt;
            p.special_cooldown = (p.special_cooldown - dt).max(0.0);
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
            let width = kind.stats().width;
            let x = base_front(side) - side.dir() * width / 2.0;
            let blocked = self.units.iter().any(|u| {
                u.side == side && (u.x - x).abs() < (u.kind.stats().width + width) / 2.0
            });
            if blocked || self.count(side) >= UNIT_CAP {
                self.players[i].train_left = 0.0;
                continue;
            }
            self.players[i].queue.remove(0);
            if let Some(next) = self.players[i].queue.first() {
                self.players[i].train_left = next.stats().train;
            }
            self.spawn(side, kind);
            self.events.push(Event::Trained(side));
        }
    }

    fn fight(&mut self, dt: f32) {
        // Damage lands after everyone has chosen, so neither side gets to strike first.
        let mut unit_hits: Vec<(u32, f32)> = Vec::new();
        let mut base_hits = [0.0f32; 2];
        // Everyone judges distances from where things stood before this tick.
        let before = self.units.clone();
        for i in 0..self.units.len() {
            let me = before[i];
            let s = me.kind.stats();
            let dir = me.side.dir();
            let front = me.x + dir * s.width / 2.0;

            // Nearest enemy, measured edge to edge.
            let mut target: Option<(u32, f32, f32)> = None;
            // How far we can walk before bumping into someone.
            let mut room = f32::MAX;
            for other in &before {
                if other.id == me.id {
                    continue;
                }
                let gap = (other.x - me.x) * dir - (s.width + other.kind.stats().width) / 2.0;
                let ahead = (other.x - me.x) * dir > 0.0;
                if other.side != me.side {
                    if target.is_none_or(|t| gap < t.1) {
                        target = Some((other.id, gap, other.x));
                    }
                    room = room.min(gap);
                } else if ahead {
                    room = room.min(gap - 1.0);
                }
            }
            let base_gap = (base_front(me.side.other()) - front) * dir;
            room = room.min(base_gap);

            let hit_unit = target.filter(|t| t.1 <= s.range + 0.5);
            let hit_base = hit_unit.is_none() && base_gap <= s.range + 0.5;
            let step = if hit_unit.is_some() || hit_base {
                0.0
            } else {
                (s.speed * dt).min(room.max(0.0))
            };

            let u = &mut self.units[i];
            u.x += dir * step;
            u.walking = step > 0.01;
            u.cooldown = (u.cooldown - dt).max(0.0);
            u.swing = (u.swing - dt).max(0.0);
            if u.cooldown > 0.0 || (hit_unit.is_none() && !hit_base) {
                continue;
            }
            u.cooldown = s.cooldown;
            u.swing = 0.2;
            let damage = s.damage * self.players[me.side.index()].strength;
            let to_x = match hit_unit {
                Some((id, _, x)) => {
                    unit_hits.push((id, damage));
                    x
                }
                None => {
                    // The beast is the siege unit.
                    let siege = if me.kind == UnitKind::Mossback { 2.0 } else { 1.0 };
                    base_hits[me.side.other().index()] += damage * siege;
                    base_front(me.side.other())
                }
            };
            if me.kind == UnitKind::Slinger {
                self.shots.push(Shot { from_x: me.x, to_x, from_turret: None, age: 0.0, tar: false });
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
                let s = t.kind.stats();
                let wall = base_front(side);
                // Aim at whoever is closest to our wall.
                let target = self
                    .units
                    .iter()
                    .filter(|u| u.side != side && u.hp > 0.0 && (u.x - wall).abs() <= s.range)
                    .min_by(|a, b| (a.x - wall).abs().total_cmp(&(b.x - wall).abs()))
                    .map(|u| u.x);
                let Some(x) = target else {
                    continue;
                };
                let mut struck = false;
                for u in self.units.iter_mut().filter(|u| u.side != side) {
                    let hit = if s.splash > 0.0 {
                        (u.x - x).abs() <= s.splash
                    } else {
                        !struck && u.x == x
                    };
                    if hit {
                        u.hp -= t.damage();
                        struck = true;
                    }
                }
                if let Some(t) = self.players[side.index()].turrets[slot].as_mut() {
                    t.cooldown = s.cooldown;
                }
                self.shots.push(Shot {
                    from_x: wall,
                    to_x: x,
                    from_turret: Some(slot),
                    age: 0.0,
                    tar: t.kind == TurretKind::TarPot,
                });
                self.events.push(Event::TurretFired);
            }
        }
    }

    fn stampede(&mut self, dt: f32) {
        for s in &mut self.stampedes {
            let new_x = s.x + s.side.dir() * SPECIAL_SPEED * dt;
            let (lo, hi) = (s.hit_before.min(new_x), s.hit_before.max(new_x));
            for u in self.units.iter_mut().filter(|u| u.side != s.side) {
                // Half-open, so nobody is trampled twice.
                if u.x >= lo && u.x < hi {
                    u.hp -= SPECIAL_DAMAGE;
                }
            }
            // The herd slams into the far wall once, as it arrives.
            let wall = base_front(s.side.other());
            if (wall - s.x) * s.side.dir() > 0.0 && (wall - new_x) * s.side.dir() <= 0.0 {
                self.players[s.side.other().index()].base_hp -= SPECIAL_BASE_DAMAGE;
                self.events.push(Event::BaseHit(s.side.other()));
            }
            s.x = new_x;
            s.hit_before = new_x;
        }
        self.stampedes.retain(|s| s.x > 0.0 && s.x < FIELD_W);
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
            killer.gold += u.kind.kill_gold();
            killer.xp += u.kind.kill_xp();
            killer.kills += 1;
            self.events.push(Event::Died(u.side));
            self.units.remove(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / TICK) as usize {
            g.step(TICK);
        }
    }

    #[test]
    fn training_costs_gold_and_takes_time() {
        let mut g = Game::new(1.0);
        assert!(g.apply(Side::Player, Action::Train(UnitKind::Clubber)));
        assert_eq!(g.players[0].gold, START_GOLD - 15.0);
        assert_eq!(g.units.len(), 0);
        run(&mut g, 1.7);
        assert_eq!(g.count(Side::Player), 1);
    }

    #[test]
    fn cannot_overspend_or_overfill_the_queue() {
        let mut g = Game::new(1.0);
        g.players[0].gold = 10.0;
        assert!(!g.apply(Side::Player, Action::Train(UnitKind::Clubber)));
        assert_eq!(g.players[0].gold, 10.0);
        g.players[0].gold = 1000.0;
        for _ in 0..QUEUE_MAX {
            assert!(g.apply(Side::Player, Action::Train(UnitKind::Clubber)));
        }
        assert!(!g.apply(Side::Player, Action::Train(UnitKind::Clubber)));
    }

    #[test]
    fn kills_pay_gold_and_xp() {
        let mut g = Game::new(1.0);
        g.spawn(Side::Enemy, UnitKind::Clubber);
        g.units[0].hp = 0.0;
        let before = g.players[0].gold;
        g.step(TICK);
        assert_eq!(g.players[0].xp, UnitKind::Clubber.kill_xp());
        assert!(g.players[0].gold >= before + UnitKind::Clubber.kill_gold());
        assert!(g.units.is_empty());
    }

    #[test]
    fn equal_units_meet_and_neither_side_is_favoured() {
        let mut g = Game::new(1.0);
        g.spawn(Side::Player, UnitKind::Clubber);
        g.spawn(Side::Enemy, UnitKind::Clubber);
        run(&mut g, 30.0);
        assert!(g.units.is_empty(), "both should die together: {:?}", g.units);
    }

    #[test]
    fn friends_queue_instead_of_overlapping() {
        let mut g = Game::new(1.0);
        g.spawn(Side::Player, UnitKind::Mossback);
        run(&mut g, 3.0);
        g.spawn(Side::Player, UnitKind::Clubber);
        run(&mut g, 60.0);
        let (a, b) = (g.units[0], g.units[1]);
        assert!(a.x - b.x >= (a.kind.stats().width + b.kind.stats().width) / 2.0 - 0.01);
    }

    #[test]
    fn destroying_the_base_wins() {
        let mut g = Game::new(1.0);
        g.players[1].base_hp = 5.0;
        g.spawn(Side::Player, UnitKind::Clubber);
        run(&mut g, 30.0);
        assert_eq!(g.winner, Some(Side::Player));
        assert!(!g.apply(Side::Player, Action::Train(UnitKind::Clubber)));
    }

    #[test]
    fn turret_build_upgrade_sell() {
        let mut g = Game::new(1.0);
        g.players[0].gold = 1000.0;
        assert!(!g.apply(Side::Player, Action::Build(1, TurretKind::Pebbler)), "slot locked");
        assert!(g.apply(Side::Player, Action::Build(0, TurretKind::Pebbler)));
        assert!(!g.apply(Side::Player, Action::Build(0, TurretKind::TarPot)), "occupied");
        assert!(g.apply(Side::Player, Action::Upgrade(0)));
        assert!(g.apply(Side::Player, Action::Upgrade(0)));
        assert!(!g.apply(Side::Player, Action::Upgrade(0)), "max level");
        assert_eq!(g.players[0].turrets[0].unwrap().damage(), 12.0);
        let gold = g.players[0].gold;
        assert!(g.apply(Side::Player, Action::Sell(0)));
        assert_eq!(g.players[0].gold, gold + 125.0);
        assert!(!g.apply(Side::Player, Action::Sell(0)));
        assert!(g.apply(Side::Player, Action::UnlockSlot));
        assert!(g.apply(Side::Player, Action::Build(1, TurretKind::TarPot)));
    }

    #[test]
    fn bad_slot_numbers_are_refused() {
        let mut g = Game::new(1.0);
        g.players[0].gold = 9999.0;
        assert!(!g.apply(Side::Player, Action::Build(9, TurretKind::Pebbler)));
        assert!(!g.apply(Side::Player, Action::Upgrade(9)));
        assert!(!g.apply(Side::Player, Action::Sell(9)));
    }

    #[test]
    fn turrets_shoot_enemies_in_range() {
        let mut g = Game::new(1.0);
        assert!(g.apply(Side::Player, Action::Build(0, TurretKind::Pebbler)));
        g.spawn(Side::Enemy, UnitKind::Mossback);
        g.units[0].x = base_front(Side::Player) + 50.0;
        run(&mut g, 1.0);
        assert!(g.units[0].hp < UnitKind::Mossback.stats().hp);
    }

    #[test]
    fn special_hits_each_enemy_once_then_cools_down() {
        let mut g = Game::new(1.0);
        assert!(!g.apply(Side::Player, Action::Special), "not charged yet");
        g.players[0].special_cooldown = 0.0;
        g.spawn(Side::Enemy, UnitKind::Mossback);
        g.spawn(Side::Player, UnitKind::Clubber);
        g.units[0].x = 250.0;
        assert!(g.apply(Side::Player, Action::Special));
        assert!(!g.apply(Side::Player, Action::Special));
        run(&mut g, 3.0);
        let hp = |g: &Game, side| g.units.iter().find(|u| u.side == side).unwrap().hp;
        assert_eq!(hp(&g, Side::Enemy), UnitKind::Mossback.stats().hp - SPECIAL_DAMAGE);
        assert_eq!(hp(&g, Side::Player), UnitKind::Clubber.stats().hp);
        assert!(g.stampedes.is_empty());
    }
}
