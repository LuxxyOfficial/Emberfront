//! Screens, buttons, camera and input. Platform independent.

use crate::ai::{Ai, Difficulty};
use crate::art;
use crate::data::*;
use crate::game::{Action, Event, Game, Side, FIELD_W, QUEUE_MAX, SLOTS, TICK};
use crate::gfx::{Canvas, H, W};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Start(Difficulty),
    Act(Action),
    SelectSlot(usize),
    ToggleMusic,
    ToggleSound,
    TogglePause,
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Left,
    Right,
    Space,
    Escape,
    Pause,
    Music,
    Sound,
    Upgrade,
    Sell,
    Evolve,
}

struct Button {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    cmd: Command,
    label: String,
    sub: String,
    enabled: bool,
}

impl Button {
    fn contains(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }
}

/// The minimap strip: left, top, width, height.
const MAP: (i32, i32, i32, i32) = (150, 252, 180, 14);
const CAM_MAX: f32 = FIELD_W - W as f32;

/// Short form of large numbers, so prices fit on buttons.
pub fn short(n: u32) -> String {
    match n {
        0..=9_999 => n.to_string(),
        _ if n % 1_000 == 0 => format!("{}K", n / 1_000),
        _ => format!("{}.{}K", n / 1_000, n % 1_000 / 100),
    }
}

pub struct App {
    pub screen: Screen,
    pub game: Game,
    pub ai: Ai,
    pub selected: Option<usize>,
    pub music_on: bool,
    pub sfx_on: bool,
    pub mouse: (i32, i32),
    /// Left edge of the view, in world pixels.
    pub cam: f32,
    /// Which arrow keys are held: -1, 0 or 1.
    pub pan: i8,
    clock: f32,
    games: u32,
}

impl Default for App {
    fn default() -> Self {
        App {
            screen: Screen::Title,
            game: Game::default(),
            ai: Ai::new(Side::Enemy, Difficulty::Normal, 1),
            selected: None,
            music_on: true,
            sfx_on: true,
            mouse: (-1, -1),
            cam: 0.0,
            pan: 0,
            clock: 0.0,
            games: 0,
        }
    }
}

impl App {
    pub fn start(&mut self, d: Difficulty) {
        self.games += 1;
        let seed = (self.clock * 1000.0) as u32 ^ (self.games.wrapping_mul(2_654_435_761));
        self.game = d.new_game();
        self.ai = Ai::new(Side::Enemy, d, seed);
        self.selected = None;
        self.cam = 0.0;
        self.screen = Screen::Playing;
    }

    /// Advance one tick. Sound events are appended to `sounds`.
    pub fn update(&mut self, sounds: &mut Vec<Event>) {
        self.clock += TICK;
        if self.screen == Screen::Playing {
            // Scroll with the arrow keys, or by resting the mouse at an edge.
            let (mx, my) = self.mouse;
            let edge = if my > 60 && my < H && (0..14).contains(&mx) {
                -1
            } else if my > 60 && my < H && (W - 14..W).contains(&mx) {
                1
            } else {
                0
            };
            let push = (self.pan as i32 + edge).clamp(-1, 1) as f32;
            self.cam = (self.cam + push * 420.0 * TICK).clamp(0.0, CAM_MAX);

            self.ai.update(&mut self.game, TICK);
            self.game.step(TICK);
            if self.game.winner.is_some() {
                self.screen = Screen::Over;
                self.selected = None;
            }
        }
        sounds.append(&mut self.game.events);
    }

    pub fn run(&mut self, cmd: Command) {
        match cmd {
            Command::Start(d) => self.start(d),
            Command::Act(a) => {
                if self.screen == Screen::Playing {
                    self.game.apply(Side::Player, a);
                }
            }
            Command::SelectSlot(s) => {
                self.selected = if self.selected == Some(s) { None } else { Some(s) };
            }
            Command::ToggleMusic => self.music_on = !self.music_on,
            Command::ToggleSound => self.sfx_on = !self.sfx_on,
            Command::TogglePause => {
                self.screen = match self.screen {
                    Screen::Playing => Screen::Paused,
                    Screen::Paused => Screen::Playing,
                    other => other,
                }
            }
            Command::Title => {
                self.screen = Screen::Title;
                self.selected = None;
                self.cam = 0.0;
            }
        }
    }

    pub fn click(&mut self, x: i32, y: i32) {
        if let Some(b) = self.buttons().into_iter().find(|b| b.contains((x, y))) {
            if b.enabled {
                self.run(b.cmd);
            }
            return;
        }
        if self.screen != Screen::Playing {
            return;
        }
        let (mx, my, mw, mh) = MAP;
        if x >= mx && x < mx + mw && y >= my && y < my + mh {
            let world = (x - mx) as f32 / mw as f32 * FIELD_W;
            self.cam = (world - W as f32 / 2.0).clamp(0.0, CAM_MAX);
            return;
        }
        // Clicking a slot on your own base selects it.
        let slot = (0..SLOTS).find(|&s| {
            let (sx, sy) = art::slot_pos(Side::Player, s);
            (x + self.cam as i32 - sx).abs() <= 9 && (y - sy).abs() <= 8
        });
        match slot {
            Some(s) => self.run(Command::SelectSlot(s)),
            None => self.selected = None,
        }
    }

    pub fn key(&mut self, key: Key) {
        let act = |a| Command::Act(a);
        match (self.screen, key) {
            (_, Key::Music) => self.run(Command::ToggleMusic),
            (_, Key::Sound) => self.run(Command::ToggleSound),
            (Screen::Title, Key::Digit(n @ 1..=4)) => self.start(Difficulty::ALL[n as usize - 1]),
            (Screen::Playing, Key::Digit(n @ 1..=4)) => self.run(act(Action::Train(n as usize - 1))),
            (Screen::Playing, Key::Digit(n @ 5..=8)) => self.run(Command::SelectSlot(n as usize - 5)),
            (Screen::Playing, Key::Space) => self.run(act(Action::Special)),
            (Screen::Playing, Key::Evolve) => self.run(act(Action::Evolve)),
            (Screen::Playing, Key::Upgrade) => {
                if let Some(s) = self.selected {
                    self.run(act(Action::Upgrade(s)));
                }
            }
            (Screen::Playing, Key::Sell) => {
                if let Some(s) = self.selected {
                    self.run(act(Action::Sell(s)));
                }
            }
            (Screen::Playing, Key::Escape) if self.selected.is_some() => self.selected = None,
            (Screen::Playing | Screen::Paused, Key::Pause | Key::Escape) => {
                self.run(Command::TogglePause)
            }
            (Screen::Over, Key::Escape | Key::Space) => self.run(Command::Title),
            _ => {}
        }
    }

    fn buttons(&self) -> Vec<Button> {
        let mut v = Vec::with_capacity(20);
        let mut add = |x, y, w, h, cmd, label: &str, sub: String, enabled| {
            v.push(Button { x, y, w, h, cmd, label: label.to_string(), sub, enabled })
        };
        let onoff = |on| if on { "ON" } else { "OFF" }.to_string();
        add(398, 4, 38, 22, Command::ToggleMusic, "MUSIC", onoff(self.music_on), true);
        add(439, 4, 38, 22, Command::ToggleSound, "SOUND", onoff(self.sfx_on), true);

        match self.screen {
            Screen::Title => {
                for (i, d) in Difficulty::ALL.into_iter().enumerate() {
                    add(78 + i as i32 * 82, 142, 74, 24, Command::Start(d), d.name(), format!("KEY {}", i + 1), true);
                }
            }
            Screen::Paused => {
                add(180, 140, 120, 22, Command::TogglePause, "RESUME", String::new(), true);
                add(180, 168, 120, 22, Command::Title, "QUIT TO MENU", String::new(), true);
            }
            Screen::Over => add(180, 150, 120, 22, Command::Title, "MAIN MENU", String::new(), true),
            Screen::Playing => {
                let p = self.game.player(Side::Player);
                for (i, k) in units_of(p.age).enumerate() {
                    let cost = UNITS[k].cost;
                    let can = p.gold >= cost && p.queue.len() < QUEUE_MAX;
                    add(96 + i as i32 * 39, 4, 37, 40, Command::Act(Action::Train(i)), "", short(cost), can);
                }
                for s in 0..SLOTS {
                    let sub = match p.turrets[s] {
                        Some(t) => format!("L{}", t.level),
                        None if s < p.unlocked_slots => "-".into(),
                        None => "$".into(),
                    };
                    add(256 + s as i32 * 21, 4, 19, 22, Command::SelectSlot(s), ["T1", "T2", "T3", "T4"][s], sub, true);
                }
                let cd = p.special_cooldown;
                let sub = if cd > 0.0 { format!("{}S", cd.ceil()) } else { "READY".into() };
                add(343, 4, 52, 22, Command::Act(Action::Special), SPECIALS[p.age].name, sub, cd <= 0.0);
                if let Some(need) = p.next_age_xp() {
                    let label = if p.can_evolve() { "EVOLVE!" } else { "EVOLVE" };
                    add(343, 29, 92, 13, Command::Act(Action::Evolve), label, String::new(), p.xp >= need);
                }
                add(439, 29, 38, 13, Command::TogglePause, "PAUSE", String::new(), true);

                if let Some(s) = self.selected {
                    let (x, y, w) = (96, 58, 92);
                    match p.turrets[s] {
                        Some(t) => {
                            match t.upgrade_cost() {
                                Some(c) => add(x, y, w, 22, Command::Act(Action::Upgrade(s)), "UPGRADE", format!("${}", short(c)), p.gold >= c),
                                None => add(x, y, w, 22, Command::Act(Action::Upgrade(s)), "UPGRADE", "MAXED".into(), false),
                            }
                            add(x + w + 3, y, w, 22, Command::Act(Action::Sell(s)), "SELL", format!("+${}", short(t.sell_value())), true);
                        }
                        None if s < p.unlocked_slots => {
                            for i in 0..3 {
                                let t = &TURRETS[p.age * 3 + i];
                                add(x + i as i32 * (w + 3), y, w, 22, Command::Act(Action::Build(s, i)), t.name, format!("${}", short(t.cost)), p.gold >= t.cost);
                            }
                        }
                        None => {
                            if let Some(c) = p.slot_cost() {
                                add(x, y, w * 2, 22, Command::Act(Action::UnlockSlot), "UNLOCK NEXT SLOT", format!("${}", short(c)), p.gold >= c);
                            }
                        }
                    }
                }
            }
        }
        v
    }

    pub fn draw(&self, c: &mut Canvas) {
        let g = &self.game;
        let cam = self.cam as i32;
        art::background(c, g.players[0].age, cam, self.clock);
        // The title screen shows both camps side by side without scrolling.
        if self.screen == Screen::Title {
            c.ox = 0;
            art::base(c, Side::Player, 0, 1.0);
            c.ox = W - FIELD_W as i32;
            art::base(c, Side::Enemy, 0, 1.0);
        } else {
            art::camp(c, g, Side::Player);
            art::camp(c, g, Side::Enemy);
            for u in &g.units {
                art::unit(c, u, g.time);
            }
            art::effects(c, g);
        }
        c.ox = 0;
        if self.screen != Screen::Title {
            self.hud(c);
        }
        match self.screen {
            Screen::Title => {
                c.text_centred(W / 2 + 1, 58, "EMBERFRONT", art::INK, 5);
                c.text_centred(W / 2, 56, "EMBERFRONT", art::GOLD, 5);
                c.text_centred(W / 2, 104, "FIVE AGES, ONE FRONT LINE", art::PAPER, 1);
                c.text_centred(W / 2, 126, "CHOOSE YOUR OPPONENT", art::PAPER, 1);
                c.text_centred(W / 2, 232, "KILLS PAY GOLD AND XP. BREAK THE ENEMY BASE TO WIN.", art::PAPER, 1);
                c.text_centred(W / 2, 245, "1-4 TRAIN  5-8 TURRETS  E EVOLVE  SPACE SPECIAL", art::PAPER, 1);
                c.text_centred(W / 2, 257, "ARROWS SCROLL  P PAUSE  M/N MUTE", art::PAPER, 1);
            }
            Screen::Paused => {
                c.dim();
                c.text_centred(W / 2, 100, "PAUSED", art::PAPER, 3);
            }
            Screen::Over => {
                c.dim();
                let (title, col) = match g.winner {
                    Some(Side::Player) => ("VICTORY!", art::GOLD),
                    _ => ("DEFEAT", art::team(Side::Enemy)),
                };
                c.text_centred(W / 2, 90, title, col, 4);
                let line = format!(
                    "{}  TIME {}:{:02}  KILLS {}  {}",
                    self.ai.difficulty.name(),
                    g.time as u32 / 60,
                    g.time as u32 % 60,
                    g.players[0].kills,
                    AGE_NAMES[g.players[0].age]
                );
                c.text_centred(W / 2, 130, &line, art::PAPER, 1);
            }
            Screen::Playing => {}
        }
        let mut hint = None;
        for b in self.buttons() {
            let over = b.contains(self.mouse);
            let hover = b.enabled && over;
            let picked = matches!(b.cmd, Command::SelectSlot(s) if self.selected == Some(s));
            c.rect(b.x, b.y, b.w, b.h, if hover { 0x6a5140 } else { 0x43332c });
            c.frame(b.x, b.y, b.w, b.h, if picked || hover { art::GOLD } else { art::INK });
            let col = if b.enabled { art::PAPER } else { 0x8a7d74 };
            let price = if b.enabled { art::GOLD } else { col };
            let cx = b.x + b.w / 2;
            if let Command::Act(Action::Train(i)) = b.cmd {
                let k = units_of(g.players[0].age).start + i;
                art::portrait(c, k, cx, b.y + 30);
                c.text_centred(cx, b.y + b.h - 9, &b.sub, price, 1);
                if over {
                    let u = &UNITS[k];
                    hint = Some(format!("{}  ${}  HP {}  HIT {}", u.name, u.cost, u.hp as u32, u.melee as u32));
                }
            } else if b.sub.is_empty() {
                c.text_centred(cx, b.y + (b.h - 7) / 2, &b.label, col, 1);
            } else {
                c.text_centred(cx, b.y + 3, &b.label, col, 1);
                c.text_centred(cx, b.y + 12, &b.sub, price, 1);
            }
        }
        if let Some(text) = hint {
            c.text_centred(W / 2, 48, &text, art::PAPER, 1);
        }
    }

    fn hud(&self, c: &mut Canvas) {
        let g = &self.game;
        let p = g.player(Side::Player);
        c.rect(3, 3, 89, 46, 0x43332c);
        c.frame(3, 3, 89, 46, art::INK);
        c.text(8, 7, &format!("GOLD {}", short(p.gold)), art::GOLD);
        let xp = match p.next_age_xp() {
            Some(need) => format!("XP {}/{}", short(p.xp), short(need)),
            None => format!("XP {}", short(p.xp)),
        };
        c.text(8, 16, &xp, art::PAPER);
        c.text(8, 25, AGE_NAMES[p.age], art::PAPER);
        // Training queue and progress.
        for i in 0..QUEUE_MAX {
            let x = 8 + i as i32 * 8;
            c.frame(x, 34, 7, 7, art::PAPER);
            if i < p.queue.len() {
                c.rect(x + 2, 36, 3, 3, art::GOLD);
            }
        }
        if let Some(&k) = p.queue.first() {
            let done = 1.0 - (p.train_left / UNITS[k].train).clamp(0.0, 1.0);
            c.rect(8, 43, (done * 39.0) as i32, 3, art::GOLD);
        }
        for side in [Side::Player, Side::Enemy] {
            let p = g.player(side);
            let x = if side == Side::Player { 4 } else { W - 84 };
            let y = H - 34;
            c.rect(x, y, 80, 8, art::INK);
            c.rect(x + 1, y + 1, (78.0 * p.base_hp.max(0.0) / p.base_max()).ceil() as i32, 6, art::team(side));
            c.text(x, y + 11, &format!("{}", p.base_hp.max(0.0).ceil() as u32), art::PAPER);
            c.text(x, y - 10, AGE_NAMES[p.age], art::PAPER);
        }
        // Minimap: the whole field, your view and everyone on it.
        let (mx, my, mw, mh) = MAP;
        let to_map = |x: f32| mx + (x / FIELD_W * mw as f32) as i32;
        c.rect(mx, my, mw, mh, art::INK);
        c.frame(to_map(self.cam), my, to_map(self.cam + W as f32) - to_map(self.cam), mh, art::PAPER);
        for u in &g.units {
            let tall = if UNITS[u.kind].width() > 12.0 { 8 } else { 4 };
            c.rect(to_map(u.x) - 1, my + mh - 3 - tall, 2, tall, art::team(u.side));
        }
        c.text_centred(W / 2, H - 28, &format!("{} AI", self.ai.difficulty.name()), art::PAPER, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_click_starts_and_pause_freezes() {
        let mut app = App::default();
        app.click(100, 150);
        assert_eq!(app.screen, Screen::Playing);
        assert_eq!(app.ai.difficulty, Difficulty::Easy);
        app.key(Key::Pause);
        let t = app.game.time;
        app.update(&mut Vec::new());
        assert_eq!(app.game.time, t);
    }

    #[test]
    fn buttons_train_build_and_evolve() {
        let mut app = App::default();
        app.key(Key::Digit(2));
        app.click(100, 20);
        assert_eq!(app.game.players[0].queue, [0]);
        app.key(Key::Digit(5));
        app.click(100, 65);
        assert!(app.game.players[0].turrets[0].is_some());
        app.game.players[0].xp = 4_000;
        app.click(370, 35);
        assert_eq!(app.game.players[0].age, 1);
    }

    #[test]
    fn the_view_scrolls_within_the_field() {
        let mut app = App::default();
        app.start(Difficulty::Normal);
        app.pan = 1;
        for _ in 0..120 {
            app.update(&mut Vec::new());
        }
        assert_eq!(app.cam, CAM_MAX);
        app.pan = 0;
        app.click(MAP.0, MAP.1 + 2);
        assert_eq!(app.cam, 0.0);
    }

    #[test]
    fn draws_every_screen_and_age() {
        let mut app = App::default();
        let mut c = Canvas::default();
        app.draw(&mut c);
        app.start(Difficulty::Hard);
        for age in 0..AGES {
            app.game.players[0].age = age;
            app.game.players[1].age = age;
            for k in units_of(age) {
                app.game.spawn(Side::Player, k);
                app.game.spawn(Side::Enemy, k);
            }
            for s in [Screen::Playing, Screen::Paused, Screen::Over] {
                app.screen = s;
                app.draw(&mut c);
            }
        }
    }

    #[test]
    fn large_prices_are_shortened() {
        assert_eq!([short(175), short(10_000), short(150_000), short(45_500)], ["175", "10K", "150K", "45.5K"]);
    }
}
