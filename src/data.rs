//! Numbers for every age. Costs, health, damage, attack timings and turret
//! figures follow the original game as recorded in decompiled ports of it
//! (40 frames = 1 second); names are our own. The walk between the bases is the
//! original's length; unit sizes and unit shooting distances are scaled to our
//! smaller sprites so the same number of shooters fit behind a fighter.

pub const AGES: usize = 5;
pub const AGE_NAMES: [&str; AGES] = ["FLINT AGE", "IRON AGE", "POWDER AGE", "ENGINE AGE", "STAR AGE"];
/// Total XP needed to leave each age.
pub const EVOLVE_XP: [u32; AGES - 1] = [4_000, 14_000, 45_000, 200_000];
/// Evolving adds 300 times the new age number.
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
    pub body: Body,
    /// Length of one melee attack, and when in it the blows land (0 = none).
    pub swing: (f32, [f32; 2]),
    /// The same for shooting while standing.
    pub shot: (f32, f32),
    /// And for shooting on the march, which is often slower.
    pub walk_shot: (f32, f32),
}

/// Everybody marches at the same pace.
pub const UNIT_SPEED: f32 = 28.0;

impl UnitDef {
    pub fn width(&self) -> f32 {
        match self.body {
            Body::Foot => 14.0,
            Body::Giant => 18.0,
            Body::Cannon => 24.0,
            Body::Beast => 28.0,
            Body::Horse => 30.0,
            Body::Mech => 32.0,
            Body::Tank => 44.0,
        }
    }
}

const fn s(frames: u32) -> f32 {
    frames as f32 / 40.0
}

macro_rules! unit {
    ($n:expr, $c:expr, $hp:expr, $m:expr, $r:expr, $rg:expr, $t:expr, $b:ident,
     $len:expr, $a:expr, $z:expr, $slen:expr, $sat:expr, $wlen:expr, $wat:expr) => {
        UnitDef {
            name: $n, cost: $c, hp: $hp, melee: $m, ranged: $r, range: $rg, train: s($t), body: Body::$b,
            swing: (s($len), [s($a), s($z)]), shot: (s($slen), s($sat)), walk_shot: (s($wlen), s($wat)),
        }
    };
}

pub static UNITS: [UnitDef; 16] = [
    unit!("CLUBBER", 15, 55.0, 16.0, 0.0, 0.0, 40, Foot, 40, 20, 0, 0, 0, 0, 0),
    unit!("SLINGER", 25, 42.0, 10.0, 8.0, 38.0, 40, Foot, 40, 20, 0, 32, 26, 43, 30),
    unit!("MOSSBACK", 100, 160.0, 40.0, 0.0, 0.0, 100, Beast, 45, 21, 0, 0, 0, 0, 0),
    unit!("BLADESMAN", 50, 100.0, 35.0, 0.0, 0.0, 70, Foot, 99, 33, 76, 0, 0, 0, 0),
    unit!("CROSSBOW", 75, 80.0, 20.0, 9.0, 50.0, 50, Foot, 99, 38, 79, 40, 15, 40, 16),
    unit!("DESTRIER", 500, 300.0, 60.0, 0.0, 0.0, 100, Horse, 52, 23, 0, 0, 0, 0, 0),
    unit!("DUELIST", 200, 200.0, 79.0, 0.0, 0.0, 100, Foot, 84, 19, 62, 0, 0, 0, 0),
    unit!("FUSILIER", 400, 160.0, 40.0, 20.0, 50.0, 100, Foot, 46, 13, 0, 46, 13, 48, 1),
    unit!("BOMBARD", 1_000, 600.0, 120.0, 0.0, 0.0, 200, Cannon, 78, 27, 0, 0, 0, 0, 0),
    unit!("TRENCHER", 1_500, 350.0, 100.0, 0.0, 0.0, 100, Foot, 30, 14, 0, 0, 0, 0, 0),
    unit!("RIFLEMAN", 2_000, 300.0, 60.0, 30.0, 50.0, 100, Foot, 21, 7, 0, 21, 7, 48, 3),
    unit!("IRONCLAD", 7_000, 1_200.0, 300.0, 0.0, 0.0, 300, Tank, 63, 30, 0, 0, 0, 0, 0),
    unit!("ARC BLADE", 5_000, 1_000.0, 250.0, 0.0, 0.0, 100, Foot, 37, 23, 0, 0, 0, 0, 0),
    unit!("PULSER", 6_000, 800.0, 130.0, 80.0, 50.0, 100, Foot, 56, 21, 44, 14, 6, 38, 21),
    unit!("STRIDER", 20_000, 3_000.0, 600.0, 0.0, 0.0, 300, Mech, 90, 13, 0, 0, 0, 0, 0),
    unit!("PARAGON", 150_000, 4_000.0, 400.0, 400.0, 60.0, 100, Giant, 56, 21, 44, 14, 6, 38, 21),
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

/// Ranges are measured from the wall; the original's turrets sit a little behind it.
pub static TURRETS: [TurretDef; 15] = [
    turret!("PEBBLER", 100, 12.0, 60, 250.0, 0.0),
    turret!("NETTLER", 200, 5.0, 11, 200.0, 0.0),
    turret!("BOULDER", 500, 25.0, 70, 300.0, 12.0),
    turret!("MANGONEL", 500, 40.0, 140, 300.0, 0.0),
    turret!("PITCHER", 750, 50.0, 140, 300.0, 18.0),
    turret!("CAULDRON", 1_000, 80.0, 100, 60.0, 40.0),
    turret!("CULVERIN", 1_500, 30.0, 70, 400.0, 0.0),
    turret!("GREAT GUN", 3_000, 70.0, 140, 400.0, 0.0),
    turret!("MORTAR", 6_000, 100.0, 140, 400.0, 22.0),
    turret!("GATLING", 7_000, 70.0, 80, 400.0, 0.0),
    turret!("ROCKETS", 9_000, 100.0, 50, 400.0, 16.0),
    turret!("TWIN GUN", 14_000, 60.0, 22, 400.0, 0.0),
    turret!("PULSE", 24_000, 100.0, 40, 300.0, 0.0),
    turret!("LANCE", 40_000, 40.0, 10, 400.0, 0.0),
    turret!("ION SPIRE", 100_000, 60.0, 10, 400.0, 14.0),
];

pub struct SpecialDef {
    pub name: &'static str,
    /// Damage to each enemy unit it passes; zero means it heals instead.
    pub damage: f32,
}

pub static SPECIALS: [SpecialDef; AGES] = [
    SpecialDef { name: "STAMPEDE", damage: 150.0 },
    SpecialDef { name: "ARROWS", damage: 250.0 },
    SpecialDef { name: "RALLY", damage: 0.0 },
    SpecialDef { name: "BOMBERS", damage: 600.0 },
    SpecialDef { name: "STARFALL", damage: 1_000.0 },
];
