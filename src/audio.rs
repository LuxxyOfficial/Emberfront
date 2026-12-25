//! Code-generated sound effects and an original theme. Mono, 16-bit.

use crate::game::{Event, Side};

pub const RATE: u32 = 22_050;
const MAX_VOICES: usize = 12;

#[derive(Clone, Copy, PartialEq)]
enum Wave {
    Square,
    Triangle,
    Noise,
}

#[derive(Clone, Copy)]
struct Voice {
    wave: Wave,
    phase: f32,
    freq: f32,
    slide: f32,
    vol: f32,
    left: u32,
    len: u32,
    noise: u32,
    hold: f32,
    music: bool,
}

/// The "Emberfront March", written for this game. Notes are semitones from
/// A2 (110 Hz); `R` is a rest. Each step is an eighth note.
const R: i8 = -99;
const STEP: u32 = RATE * 60 / 104 / 2;
const LEAD: [i8; 64] = [
    12, R, 19, 17, 15, R, 12, R, 10, 12, 15, R, 17, R, R, R,
    19, R, 22, 19, 17, R, 15, 17, 14, R, 10, 14, 12, R, R, R,
    24, 22, 19, R, 22, 19, 17, R, 20, 19, 17, 15, 17, R, 19, R,
    15, R, 17, 19, 22, R, 19, 17, 14, 15, 17, 14, 12, R, R, R,
];
const BASS: [i8; 16] = [0, 0, -4, -2, 3, 5, -2, 0, 0, 3, -4, -2, 3, -2, -5, 0];

fn hz(semitones: i8) -> f32 {
    110.0 * 2.0f32.powf(semitones as f32 / 12.0)
}

pub struct Synth {
    voices: Vec<Voice>,
    pub music_on: bool,
    pub sfx_on: bool,
    step: usize,
    until_step: u32,
    seed: u32,
}

impl Default for Synth {
    fn default() -> Self {
        Synth {
            voices: Vec::with_capacity(MAX_VOICES + 4),
            music_on: true,
            sfx_on: true,
            step: 0,
            until_step: 0,
            seed: 0x1234_5679,
        }
    }
}

impl Synth {
    fn voice(&mut self, wave: Wave, freq: f32, slide: f32, vol: f32, secs: f32, music: bool) {
        if self.voices.len() >= MAX_VOICES {
            // Drop the oldest effect rather than a music note.
            let i = self.voices.iter().position(|v| !v.music).unwrap_or(0);
            self.voices.remove(i);
        }
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let len = (secs * RATE as f32) as u32;
        self.voices.push(Voice {
            wave, phase: 0.0, freq, slide, vol, left: len, len,
            noise: self.seed | 1, hold: 0.0, music,
        });
    }

    pub fn play(&mut self, e: Event) {
        if !self.sfx_on {
            return;
        }
        use Wave::*;
        match e {
            Event::Trained(Side::Player) => self.voice(Triangle, 330.0, 2.0, 0.25, 0.12, false),
            Event::Trained(Side::Enemy) => {}
            Event::Melee => self.voice(Noise, 1800.0, 0.3, 0.16, 0.06, false),
            Event::Sling => self.voice(Noise, 5000.0, 1.5, 0.10, 0.09, false),
            Event::TurretFired => self.voice(Square, 220.0, 0.4, 0.12, 0.09, false),
            Event::Died(_) => self.voice(Square, 300.0, 0.25, 0.14, 0.18, false),
            Event::BaseHit(_) => self.voice(Noise, 500.0, 0.5, 0.25, 0.14, false),
            Event::Special => {
                self.voice(Noise, 260.0, 1.6, 0.5, 1.8, false);
                self.voice(Triangle, 55.0, 1.5, 0.5, 1.8, false);
            }
            Event::Built => {
                self.voice(Square, 392.0, 1.0, 0.14, 0.08, false);
                self.voice(Triangle, 587.0, 1.0, 0.2, 0.16, false);
            }
            Event::Evolved(_) => {
                for (i, n) in [12i8, 19, 24].into_iter().enumerate() {
                    self.voice(Triangle, hz(n), 1.0, 0.25, 0.3 + i as f32 * 0.2, false);
                }
            }
            Event::Sold => self.voice(Triangle, 660.0, 0.5, 0.25, 0.2, false),
            Event::GameOver(winner) => {
                let notes: [f32; 3] = match winner {
                    Side::Player => [hz(12), hz(16), hz(19)],
                    Side::Enemy => [hz(12), hz(8), hz(5)],
                };
                for (i, f) in notes.iter().enumerate() {
                    self.voice(Triangle, *f, 1.0, 0.3, 0.5 + i as f32 * 0.5, false);
                }
            }
        }
    }

    fn sequence(&mut self) {
        let i = self.step % LEAD.len();
        let step_secs = STEP as f32 / RATE as f32;
        if LEAD[i] != R {
            self.voice(Wave::Square, hz(LEAD[i]), 1.0, 0.055, step_secs * 1.4, true);
        }
        if i % 2 == 0 {
            let root = BASS[(i / 4) % BASS.len()];
            let note = if i % 4 == 0 { root } else { root + 7 };
            self.voice(Wave::Triangle, hz(note - 12), 1.0, 0.20, step_secs * 1.6, true);
        }
        // War drum on 1 and 3, rim tick on 2 and 4.
        match i % 8 {
            0 | 4 => self.voice(Wave::Triangle, 95.0, 0.4, 0.30, 0.13, true),
            2 | 6 => self.voice(Wave::Noise, 3000.0, 1.0, 0.06, 0.05, true),
            _ => {}
        }
        self.step += 1;
    }

    /// Fill a buffer with the next stretch of sound.
    pub fn render(&mut self, out: &mut [i16]) {
        for sample in out.iter_mut() {
            if self.music_on {
                if self.until_step == 0 {
                    self.sequence();
                    self.until_step = STEP;
                }
                self.until_step -= 1;
            }
            let mut mix = 0.0f32;
            for v in &mut self.voices {
                if v.left == 0 || (v.music && !self.music_on) || (!v.music && !self.sfx_on) {
                    v.left = 0;
                    continue;
                }
                let done = 1.0 - v.left as f32 / v.len as f32;
                let f = v.freq * (1.0 + (v.slide - 1.0) * done);
                v.phase += f / RATE as f32;
                let wrapped = v.phase >= 1.0;
                v.phase -= v.phase.floor();
                let raw = match v.wave {
                    Wave::Square => if v.phase < 0.5 { 0.6 } else { -0.6 },
                    Wave::Triangle => 4.0 * (v.phase - 0.5).abs() - 1.0,
                    Wave::Noise => {
                        if wrapped {
                            v.noise ^= v.noise << 13;
                            v.noise ^= v.noise >> 17;
                            v.noise ^= v.noise << 5;
                            v.hold = (v.noise & 0xffff) as f32 / 32768.0 - 1.0;
                        }
                        v.hold
                    }
                };
                // Short attack to avoid clicks, then a linear fade.
                let attack = ((v.len - v.left) as f32 / 90.0).min(1.0);
                mix += raw * v.vol * attack * (1.0 - done);
                v.left -= 1;
            }
            self.voices.retain(|v| v.left > 0);
            // Headroom, so a crowded battle does not clip.
            *sample = ((mix * 0.75).clamp(-1.0, 1.0) * 30_000.0) as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loudness(s: &mut Synth) -> i32 {
        let mut buf = vec![0i16; RATE as usize];
        s.render(&mut buf);
        buf.iter().map(|&v| (v as i32).abs()).max().unwrap()
    }

    #[test]
    fn music_plays_and_mutes() {
        let mut s = Synth::default();
        assert!(loudness(&mut s) > 1000);
        s.music_on = false;
        assert_eq!(loudness(&mut s), 0);
    }

    #[test]
    fn effects_mute_separately() {
        let mut s = Synth { music_on: false, sfx_on: false, ..Synth::default() };
        s.play(Event::Special);
        assert_eq!(loudness(&mut s), 0);
        s.sfx_on = true;
        s.play(Event::Special);
        assert!(loudness(&mut s) > 1000);
    }

    #[test]
    fn voices_stay_bounded() {
        let mut s = Synth::default();
        for _ in 0..500 {
            s.play(Event::Melee);
        }
        assert!(s.voices.len() <= MAX_VOICES);
    }
}
