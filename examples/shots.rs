//! Renders sample screens to PPM files and the theme to a WAV, for checking by eye and ear.
//! `cargo run --release --example shots -- <output dir>`

use emberfront::ai::Difficulty;
use emberfront::data::{units_of, AGES};
use emberfront::app::{App, Screen};
use emberfront::audio::{Synth, RATE};
use emberfront::game::{Action, Side};
use emberfront::gfx::{Canvas, H, W};
use std::io::Write;

fn save(app: &App, dir: &str, name: &str) -> std::io::Result<()> {
    let mut c = Canvas::default();
    app.draw(&mut c);
    let mut f = std::fs::File::create(format!("{dir}/{name}.ppm"))?;
    writeln!(f, "P6 {W} {H} 255")?;
    let rgb: Vec<u8> = c.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    f.write_all(&rgb)
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut app = App::default();
    save(&app, &dir, "title")?;

    let mut sounds = Vec::new();
    for age in 0..AGES {
        app.start(Difficulty::Normal);
        app.game.players[0].age = age;
        app.game.players[1].age = age;
        app.game.players[0].gold = 500_000;
        app.game.players[0].unlocked_slots = 3;
        for slot in 0..3 {
            app.game.apply(Side::Player, Action::Build(slot, slot));
        }
        for (i, k) in units_of(age).enumerate() {
            app.game.spawn(Side::Player, k);
            app.game.units.last_mut().unwrap().x = 90.0 + 40.0 * i as f32;
            app.game.spawn(Side::Enemy, k);
            app.game.units.last_mut().unwrap().x = 420.0 - 40.0 * i as f32;
        }
        for _ in 0..45 {
            app.update(&mut sounds);
        }
        app.selected = Some(3);
        app.mouse = (100, 20);
        save(&app, &dir, &format!("age{age}"))?;
        app.selected = None;
        app.game.players[0].special_cooldown = 0.0;
        app.game.apply(Side::Player, Action::Special);
        for _ in 0..30 {
            app.update(&mut sounds);
        }
        save(&app, &dir, &format!("special{age}"))?;
    }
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
