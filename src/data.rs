//! Numbers for every age. Costs, health, damage and timings follow the original
//! game's published tables (40 frames = 1 second); names are our own. World
//! distances are about half the original's pixels.

pub const AGES: usize = 5;
pub const AGE_NAMES: [&str; AGES] = ["FLINT AGE", "IRON AGE", "POWDER AGE", "ENGINE AGE", "STAR AGE"];
/// Total XP needed to leave each age.
pub const EVOLVE_XP: [u32; AGES - 1] = [4_000, 14_000, 45_000, 200_000];
/// The first value is documented; the rest are our estimates.
pub const BASE_HP: [f32; AGES] = [500.0, 1100.0, 2000.0, 3200.0, 4700.0];
/// Price of the second, third and fourth turret slot.
pub const SLOT_COST: [u32; 3] = [1_000, 3_000, 7_500];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Foot,
    Beast,
    Horse,
    Cannon,
    Tank,
    Mech,
    Giant,
}

pub struct UnitDef {
    pub name: &'static str,
    pub cost: u32,
    pub hp: f32,
    /// Damage per hit when touching.
    pub melee: f32,
    /// Damage per shot from a distance; zero if it cannot shoot.
    pub ranged: f32,
    pub range: f32,
    pub train: f32,
    pub speed: f32,
    pub body: Body,
}

impl UnitDef {
    pub fn width(&self) -> f32 {
        match self.body {
            Body::Foot => 10.0,
            Body::Giant => 16.0,
            Body::Cannon => 20.0,
            Body::Beast | Body::Horse => 24.0,
            Body::Tank | Body::Mech => 28.0,
        }
    }
}

macro_rules! unit {
    ($n:expr, $c:expr, $hp:expr, $m:expr, $r:expr, $rg:expr, $t:expr, $s:expr, $b:ident) => {
        UnitDef { name: $n, cost: $c, hp: $hp, melee: $m, ranged: $r, range: $rg, train: $t, speed: $s, body: Body::$b }
    };
}

pub static UNITS: [UnitDef; 16] = [
    unit!("CLUBBER", 15, 55.0, 16.0, 0.0, 0.0, 1.0, 30.0, Foot),
    unit!("SLINGER", 25, 42.0, 10.0, 8.0, 50.0, 1.0, 30.0, Foot),
    unit!("MOSSBACK", 100, 160.0, 40.0, 0.0, 0.0, 2.5, 26.0, Beast),
    unit!("BLADESMAN", 50, 100.0, 32.0, 0.0, 0.0, 1.75, 30.0, Foot),
    unit!("CROSSBOW", 75, 80.0, 20.0, 9.0, 65.0, 1.25, 30.0, Foot),
    unit!("DESTRIER", 500, 300.0, 60.0, 0.0, 0.0, 2.5, 34.0, Horse),
    unit!("DUELIST", 200, 200.0, 79.0, 0.0, 0.0, 2.5, 32.0, Foot),
    unit!("FUSILIER", 400, 160.0, 40.0, 20.0, 65.0, 2.5, 30.0, Foot),
    unit!("BOMBARD", 1_000, 600.0, 120.0, 0.0, 0.0, 5.0, 22.0, Cannon),
    unit!("TRENCHER", 1_500, 350.0, 100.0, 0.0, 0.0, 2.5, 32.0, Foot),
    unit!("RIFLEMAN", 2_000, 300.0, 60.0, 30.0, 65.0, 2.5, 30.0, Foot),
    unit!("IRONCLAD", 7_000, 1_200.0, 300.0, 300.0, 50.0, 7.5, 24.0, Tank),
    unit!("ARC BLADE", 5_000, 1_000.0, 250.0, 0.0, 0.0, 2.5, 34.0, Foot),
    unit!("PULSER", 6_000, 800.0, 130.0, 80.0, 65.0, 2.5, 30.0, Foot),
    unit!("STRIDER", 20_000, 3_000.0, 600.0, 600.0, 50.0, 7.5, 24.0, Mech),
    unit!("PARAGON", 150_000, 4_000.0, 400.0, 400.0, 75.0, 10.0, 28.0, Giant),
];

/// Indices into `UNITS` that an age can train.
pub fn units_of(age: usize) -> std::ops::Range<usize> {
    age * 3..if age == AGES - 1 { 16 } else { age * 3 + 3 }
}

pub fn age_of_unit(kind: usize) -> usize {
    (kind / 3).min(AGES - 1)
}

pub struct TurretDef {
    pub name: &'static str,
    pub cost: u32,
    pub damage: f32,
    pub cooldown: f32,
    pub range: f32,
    pub splash: f32,
}

macro_rules! turret {
    ($n:expr, $c:expr, $d:expr, $frames:expr, $r:expr, $s:expr) => {
        TurretDef { name: $n, cost: $c, damage: $d, cooldown: $frames as f32 / 40.0, range: $r, splash: $s }
    };
}

pub static TURRETS: [TurretDef; 15] = [
    turret!("PEBBLER", 100, 12.0, 30, 175.0, 0.0),
    turret!("NETTLER", 200, 5.0, 11, 150.0, 0.0),
    turret!("BOULDER", 500, 25.0, 70, 200.0, 12.0),
    turret!("MANGONEL", 500, 40.0, 70, 200.0, 0.0),
    turret!("PITCHER", 750, 50.0, 70, 200.0, 18.0),
    turret!("CAULDRON", 1_000, 60.0, 40, 70.0, 24.0),
    turret!("CULVERIN", 1_500, 30.0, 35, 250.0, 0.0),
    turret!("GREAT GUN", 3_000, 70.0, 70, 250.0, 0.0),
    turret!("MORTAR", 6_000, 100.0, 70, 250.0, 22.0),
    turret!("GATLING", 7_000, 70.0, 40, 250.0, 0.0),
    turret!("ROCKETS", 9_000, 100.0, 50, 250.0, 16.0),
    turret!("TWIN GUN", 14_000, 60.0, 22, 250.0, 0.0),
    turret!("PULSE", 24_000, 50.0, 20, 200.0, 0.0),
    turret!("LANCE", 40_000, 80.0, 20, 250.0, 0.0),
    turret!("ION SPIRE", 100_000, 60.0, 10, 250.0, 14.0),
];

pub struct SpecialDef {
    pub name: &'static str,
    /// Damage to each enemy unit it passes; zero means it heals instead.
    pub damage: f32,
}

pub static SPECIALS: [SpecialDef; AGES] = [
    SpecialDef { name: "STAMPEDE", damage: 120.0 },
    SpecialDef { name: "ARROWS", damage: 250.0 },
    SpecialDef { name: "RALLY", damage: 0.0 },
    SpecialDef { name: "BOMBERS", damage: 900.0 },
    SpecialDef { name: "STARFALL", damage: 2_500.0 },
];
