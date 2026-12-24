//! Screens, buttons and input. Platform independent.

use crate::ai::{Ai, Difficulty};
use crate::art;
use crate::game::{
    slot_unlock_cost, Action, Event, Game, Side, TurretKind, UnitKind, BASE_HP, QUEUE_MAX, SLOTS,
    TICK,
};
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
    Space,
    Escape,
    Pause,
    Music,
    Sound,
    Upgrade,
    Sell,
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

pub struct App {
    pub screen: Screen,
    pub game: Game,
    pub ai: Ai,
    pub selected: Option<usize>,
    pub music_on: bool,
    pub sfx_on: bool,
    pub mouse: (i32, i32),
    clock: f32,
    games: u32,
}

impl Default for App {
    fn default() -> Self {
        App {
            screen: Screen::Title,
            game: Game::new(1.0),
            ai: Ai::new(Side::Enemy, Difficulty::Normal, 1),
            selected: None,
            music_on: true,
            sfx_on: true,
            mouse: (-1, -1),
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
        self.screen = Screen::Playing;
    }

    /// Advance one tick. Sound events are appended to `sounds`.
    pub fn update(&mut self, sounds: &mut Vec<Event>) {
        self.clock += TICK;
        if self.screen == Screen::Playing {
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
            }
        }
    }

    pub fn click(&mut self, x: i32, y: i32) {
        let hit = self
            .buttons()
            .into_iter()
            .find(|b| x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h);
        match hit {
            Some(b) => {
                if b.enabled {
                    self.run(b.cmd);
                }
            }
            None => {
                // Clicking a slot on your own base selects it.
                let slot = (0..SLOTS).find(|&s| {
                    let (sx, sy) = art::slot_pos(Side::Player, s);
                    (x - sx).abs() <= 9 && (y - sy).abs() <= 8
                });
                match slot {
                    Some(s) if self.screen == Screen::Playing => self.run(Command::SelectSlot(s)),
                    _ => self.selected = None,
                }
            }
        }
    }

    pub fn key(&mut self, key: Key) {
        match (self.screen, key) {
            (_, Key::Music) => self.run(Command::ToggleMusic),
            (_, Key::Sound) => self.run(Command::ToggleSound),
            (Screen::Title, Key::Digit(n @ 1..=3)) => self.start(Difficulty::ALL[n as usize - 1]),
            (Screen::Playing, Key::Digit(n @ 1..=3)) => {
                self.run(Command::Act(Action::Train(UnitKind::ALL[n as usize - 1])))
            }
            (Screen::Playing, Key::Digit(n @ 4..=6)) => self.run(Command::SelectSlot(n as usize - 4)),
            (Screen::Playing, Key::Space) => self.run(Command::Act(Action::Special)),
            (Screen::Playing, Key::Upgrade) => {
                if let Some(s) = self.selected {
                    self.run(Command::Act(Action::Upgrade(s)));
                }
            }
            (Screen::Playing, Key::Sell) => {
                if let Some(s) = self.selected {
                    self.run(Command::Act(Action::Sell(s)));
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
        let mut v = Vec::with_capacity(16);
        let mut add = |x, y, w, h, cmd, label: &str, sub: String, enabled| {
            v.push(Button { x, y, w, h, cmd, label: label.to_string(), sub, enabled })
        };
        // Sound controls are on every screen.
        let onoff = |on| if on { "ON" } else { "OFF" }.to_string();
        add(398, 4, 38, 22, Command::ToggleMusic, "MUSIC", onoff(self.music_on), true);
        add(439, 4, 38, 22, Command::ToggleSound, "SOUND", onoff(self.sfx_on), true);

        match self.screen {
            Screen::Title => {
                for (i, d) in Difficulty::ALL.into_iter().enumerate() {
                    add(120 + i as i32 * 84, 142, 72, 24, Command::Start(d), d.name(), format!("KEY {}", i + 1), true);
                }
            }
            Screen::Paused => {
                add(180, 140, 120, 22, Command::TogglePause, "RESUME", String::new(), true);
                add(180, 168, 120, 22, Command::Title, "QUIT TO MENU", String::new(), true);
            }
            Screen::Over => {
                add(180, 150, 120, 22, Command::Title, "MAIN MENU", String::new(), true);
            }
            Screen::Playing => {
                let p = self.game.player(Side::Player);
                for (i, k) in UnitKind::ALL.into_iter().enumerate() {
                    let s = k.stats();
                    let can = p.gold >= s.cost && p.queue.len() < QUEUE_MAX;
                    add(96 + i as i32 * 54, 4, 52, 40, Command::Act(Action::Train(k)), "", format!("${}", s.cost), can);
                }
                for s in 0..SLOTS {
                    let sub = match p.turrets[s] {
                        Some(t) => format!("LV{}", t.level),
                        None if s < p.unlocked_slots => "FREE".into(),
                        None => "LOCK".into(),
                    };
                    add(262 + s as i32 * 27, 4, 26, 22, Command::SelectSlot(s), ["T1", "T2", "T3"][s], sub, true);
                }
                let cd = p.special_cooldown;
                let sub = if cd > 0.0 { format!("{}S", cd.ceil()) } else { "READY".into() };
                add(344, 4, 52, 22, Command::Act(Action::Special), "STAMPEDE", sub, cd <= 0.0);
                add(439, 29, 38, 13, Command::TogglePause, "PAUSE", String::new(), true);

                if let Some(s) = self.selected {
                    let (x, y, w) = (262, 48, 66);
                    match p.turrets[s] {
                        Some(t) => {
                            match t.upgrade_cost() {
                                Some(c) => add(x, y, w, 22, Command::Act(Action::Upgrade(s)), "UPGRADE", format!("${c}"), p.gold >= c),
                                None => add(x, y, w, 22, Command::Act(Action::Upgrade(s)), "UPGRADE", "MAXED".into(), false),
                            }
                            add(x + w + 2, y, w, 22, Command::Act(Action::Sell(s)), "SELL", format!("+${}", t.sell_value()), true);
                        }
                        None if s < p.unlocked_slots => {
                            for (i, k) in TurretKind::ALL.into_iter().enumerate() {
                                let st = k.stats();
                                add(x + i as i32 * (w + 2), y, w, 22, Command::Act(Action::Build(s, k)), st.name, format!("${}", st.cost), p.gold >= st.cost);
                            }
                        }
                        None => {
                            if let Some(c) = slot_unlock_cost(p.unlocked_slots) {
                                add(x, y, w * 2 + 2, 22, Command::Act(Action::UnlockSlot), "UNLOCK SLOT", format!("${c}"), p.gold >= c);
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
        art::background(c, self.clock);
        for side in [Side::Player, Side::Enemy] {
            let p = g.player(side);
            art::base(c, side, p.base_hp / BASE_HP);
            for s in 0..SLOTS {
                match p.turrets[s] {
                    Some(t) => art::turret(c, side, s, t.kind == TurretKind::TarPot, t.level),
                    None => art::empty_slot(c, side, s, s >= p.unlocked_slots),
                }
            }
        }
        if self.screen != Screen::Title {
            for u in &g.units {
                art::unit(c, u, g.time);
            }
            art::effects(c, g);
            self.hud(c);
        }
        match self.screen {
            Screen::Title => {
                c.text_centred(W / 2, 58, "EMBERFRONT", art::INK, 5);
                c.text_centred(W / 2 - 1, 56, "EMBERFRONT", art::GOLD, 5);
                c.text_centred(W / 2, 104, "THE FLINT AGE", art::PAPER, 1);
                c.text_centred(W / 2, 126, "CHOOSE YOUR OPPONENT", art::PAPER, 1);
                c.text_centred(W / 2, 236, "BREAK THE ENEMY CAMP TO WIN", art::PAPER, 1);
                c.text_centred(W / 2, 250, "1-3 TRAIN  4-6 TURRETS  SPACE STAMPEDE  P PAUSE  M/N MUTE", art::PAPER, 1);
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
                    "{}  TIME {}:{:02}  KILLS {}  XP {}",
                    self.ai.difficulty.name(),
                    g.time as u32 / 60,
                    g.time as u32 % 60,
                    g.players[0].kills,
                    g.players[0].xp
                );
                c.text_centred(W / 2, 130, &line, art::PAPER, 1);
            }
            Screen::Playing => {}
        }
        for b in self.buttons() {
            let hover = b.enabled
                && self.mouse.0 >= b.x && self.mouse.0 < b.x + b.w
                && self.mouse.1 >= b.y && self.mouse.1 < b.y + b.h;
            let picked = matches!(b.cmd, Command::SelectSlot(s) if self.selected == Some(s));
            c.rect(b.x, b.y, b.w, b.h, if hover { 0x6a5140 } else { 0x43332c });
            c.frame(b.x, b.y, b.w, b.h, if picked || hover { art::GOLD } else { art::INK });
            let col = if b.enabled { art::PAPER } else { 0x8a7d74 };
            let cx = b.x + b.w / 2;
            if let Command::Act(Action::Train(k)) = b.cmd {
                art::portrait(c, k, b.x + b.w / 2, b.y + 2);
                c.text_centred(cx, b.y + b.h - 9, &b.sub, if b.enabled { art::GOLD } else { col }, 1);
            } else if b.sub.is_empty() {
                c.text_centred(cx, b.y + (b.h - 7) / 2, &b.label, col, 1);
            } else {
                c.text_centred(cx, b.y + 3, &b.label, col, 1);
                c.text_centred(cx, b.y + 12, &b.sub, if b.enabled { art::GOLD } else { col }, 1);
            }
            // Name the unit under the pointer.
            if let (true, Command::Act(Action::Train(k))) = (self.mouse.0 >= b.x && self.mouse.0 < b.x + b.w && self.mouse.1 >= b.y && self.mouse.1 < b.y + b.h, b.cmd) {
                c.text_centred(cx, b.y + b.h + 3, k.stats().name, art::PAPER, 1);
            }
        }
    }

    fn hud(&self, c: &mut Canvas) {
        let g = &self.game;
        let p = g.player(Side::Player);
        c.rect(3, 3, 89, 42, 0x43332c);
        c.frame(3, 3, 89, 42, art::INK);
        c.text(8, 8, &format!("GOLD {}", p.gold as u32), art::GOLD);
        c.text(8, 18, &format!("XP {}", p.xp), art::PAPER);
        // Training queue.
        for i in 0..QUEUE_MAX {
            let x = 8 + i as i32 * 8;
            c.frame(x, 30, 7, 7, art::PAPER);
            if i < p.queue.len() {
                c.rect(x + 2, 32, 3, 3, art::GOLD);
            }
        }
        if let Some(k) = p.queue.first() {
            let done = 1.0 - (p.train_left / k.stats().train).clamp(0.0, 1.0);
            c.rect(8, 39, (done * 39.0) as i32, 3, art::GOLD);
        }
        for side in [Side::Player, Side::Enemy] {
            let hp = g.player(side).base_hp.max(0.0);
            let x = if side == Side::Player { 4 } else { W - 64 };
            let y = H - 34;
            c.rect(x, y, 60, 8, art::INK);
            c.rect(x + 1, y + 1, (58.0 * hp / BASE_HP).ceil() as i32, 6, art::team(side));
            c.text(x, y + 11, &format!("{}", hp.ceil() as u32), art::PAPER);
        }
        c.text_centred(W / 2, H - 12, &format!("{} AI", self.ai.difficulty.name()), art::PAPER, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_click_starts_and_pause_freezes() {
        let mut app = App::default();
        app.click(130, 150);
        assert_eq!(app.screen, Screen::Playing);
        assert_eq!(app.ai.difficulty, Difficulty::Easy);
        app.key(Key::Pause);
        let t = app.game.time;
        app.update(&mut Vec::new());
        assert_eq!(app.game.time, t);
    }

    #[test]
    fn buttons_train_and_build() {
        let mut app = App::default();
        app.key(Key::Digit(2));
        app.click(100, 20);
        assert_eq!(app.game.players[0].queue, [UnitKind::Clubber]);
        app.key(Key::Digit(4));
        app.click(270, 55);
        assert!(app.game.players[0].turrets[0].is_some());
    }

    #[test]
    fn draws_every_screen() {
        let mut app = App::default();
        let mut c = Canvas::default();
        app.draw(&mut c);
        app.start(Difficulty::Hard);
        for s in [Screen::Playing, Screen::Paused, Screen::Over] {
            app.screen = s;
            app.draw(&mut c);
        }
    }
}
