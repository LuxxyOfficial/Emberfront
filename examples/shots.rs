//! Renders sample screens to PPM files and the theme to a WAV, for checking by eye and ear.
//! `cargo run --release --example shots -- <output dir>`

use emberfront::ai::{Ai, Difficulty};
use emberfront::app::{App, Screen};
use emberfront::audio::{Synth, RATE};
use emberfront::game::{Action, Side, TurretKind, UnitKind};
use emberfront::gfx::{Canvas, H, W};
use std::io::Write;

fn save(app: &App, dir: &str, name: &str) -> std::io::Result<()> {
    let mut c = Canvas::default();
    app.draw(&mut c);
    let mut f = std::fs::File::create(format!("{dir}/{name}.ppm"))?;
    write!(f, "P6 {W} {H} 255\n")?;
    let rgb: Vec<u8> = c.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    f.write_all(&rgb)
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut app = App::default();
    save(&app, &dir, "title")?;

    app.start(Difficulty::Normal);
    let mut me = Ai::new(Side::Player, Difficulty::Hard, 5);
    app.game.players[0].gold = 900.0;
    app.game.apply(Side::Player, Action::Build(0, TurretKind::Pebbler));
    app.game.apply(Side::Player, Action::Train(UnitKind::Mossback));
    let mut sounds = Vec::new();
    for i in 0..30 * 45 {
        me.update(&mut app.game, emberfront::game::TICK);
        if i % 90 == 0 {
            app.game.apply(Side::Player, Action::Train(UnitKind::Slinger));
        }
        app.update(&mut sounds);
    }
    app.selected = Some(1);
    app.mouse = (120, 20);
    save(&app, &dir, "battle")?;
    app.selected = None;
    app.game.players[0].special_cooldown = 0.0;
    app.game.apply(Side::Player, Action::Special);
    for _ in 0..20 {
        app.update(&mut sounds);
    }
    save(&app, &dir, "stampede")?;
    app.screen = Screen::Over;
    app.game.winner = Some(Side::Player);
    save(&app, &dir, "victory")?;

    // Thirty seconds of the theme as a WAV.
    let mut pcm = vec![0i16; RATE as usize * 30];
    Synth::default().render(&mut pcm);
    let data = (pcm.len() * 2) as u32;
    let mut w = std::fs::File::create(format!("{dir}/theme.wav"))?;
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data).to_le_bytes())?;
    w.write_all(b"WAVEfmt ")?;
    for v in [16u32, 0x0001_0001, RATE, RATE * 2, 0x0010_0002] {
        w.write_all(&v.to_le_bytes())?;
    }
    w.write_all(b"data")?;
    w.write_all(&data.to_le_bytes())?;
    w.write_all(&pcm.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<_>>())
}
