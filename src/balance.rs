//! Balance tests: scripted stand-ins for different kinds of player.

use super::*;
use crate::game::{Action, TICK};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    Idle,
    /// Only ever the heavy beast.
    Rush,
    /// Only the cheapest unit, never a turret.
    Spam,
    /// A turret first, a fighter in front with shooters behind, the special when
    /// it is worth it, and turrets renewed each age. What a decent player does.
    Sound,
    /// Like `Sound`, but holds troops back so fights happen under the turret,
    /// saves, and marches out in waves once ahead.
    Patient,
}

fn player(g: &mut Game, style: Style, wave: &mut bool) {
    let me = Side::Player;
    g.apply(me, Action::Evolve);
    let p = g.player(me).clone();
    let age = p.age;
    let first = units_of(age).start;
    let foes = g.count(Side::Enemy);
    let mine = g.count(me);
    let train = |g: &mut Game, nth: usize| g.player(me).queue.len() < 2 && g.apply(me, Action::Train(nth));
    match style {
        Style::Idle => {}
        Style::Rush => {
            train(g, 2);
        }
        Style::Spam => {
            train(g, 0);
        }
        Style::Sound | Style::Patient => {
            if foes >= 3 {
                g.apply(me, Action::Special);
            }
            // Turret: build the best affordable one, or replace an old-age one.
            let slot = p.turrets[..p.unlocked_slots]
                .iter()
                .position(|t| t.is_none_or(|t| t.kind / 3 < age));
            if let Some(s) = slot {
                let refund = p.turrets[s].map_or(0, |t| t.sell_value());
                let keep = if p.turrets[s].is_none() { 0 } else { UNITS[first].cost * 4 };
                let best = (0..3)
                    .rev()
                    .find(|&n| !(age == 1 && n == 2) && TURRETS[age * 3 + n].cost + keep <= p.gold + refund);
                if let Some(n) = best {
                    g.apply(me, Action::Sell(s));
                    g.apply(me, Action::Build(s, n));
                }
            } else if p.slot_cost().is_some_and(|c| p.gold > c * 2) {
                g.apply(me, Action::UnlockSlot);
            }
            let fighters = g.units.iter().filter(|u| u.side == me && UNITS[u.kind].ranged == 0.0).count();
            let gold = g.player(me).gold;
            let types = units_of(age).len().min(3);
            let cost = |n: usize| UNITS[first + n].cost;
            // Save up, then send a full wave until the money is gone.
            if gold >= (cost(0) + cost(1) + cost(2)) * 4 {
                *wave = true;
            } else if gold < cost(0) * 3 {
                *wave = false;
            }
            if age == AGES - 1 && gold >= cost(3) {
                g.apply(me, Action::Train(3));
            }
            let nth = if fighters * 2 <= mine {
                if types > 2 && gold >= cost(2) { 2 } else { 0 }
            } else {
                1
            };
            if *wave {
                while g.player(me).queue.len() < 3 && g.apply(me, Action::Train(nth)) {}
                return;
            }
            // Otherwise no more than it takes to hold them off. `Patient` waits
            // for them to come under its turret.
            let near = g.units.iter().any(|u| u.side != me && u.x < 260.0);
            if (style == Style::Sound || near) && mine < foes + 1 {
                train(g, nth);
            }
        }
    }
}

fn play(d: Difficulty, seed: u32, style: Style) -> (Option<Side>, f32, [usize; 2]) {
    let mut g = d.new_game();
    let mut foe = Ai::new(Side::Enemy, d, seed);
    // People don't react every frame.
    let mut wait = 1.0;
    let mut wave = false;
    while g.winner.is_none() && g.time < 3600.0 {
        wait -= TICK;
        if wait <= 0.0 {
            player(&mut g, style, &mut wave);
            wait = 0.5;
        }
        foe.update(&mut g, TICK);
        g.step(TICK);
        g.events.clear();
    }
    (g.winner, g.time, [g.players[0].age, g.players[1].age])
}

fn wins(d: Difficulty, style: Style, games: u32) -> (u32, f32) {
    let mut won = 0;
    let mut fastest = f32::MAX;
    for seed in 1..=games {
        let (w, t, _) = play(d, seed, style);
        if w == Some(Side::Player) {
            won += 1;
            fastest = fastest.min(t);
        }
    }
    (won, fastest)
}

#[test]
fn doing_nothing_loses_on_every_difficulty() {
    for d in Difficulty::ALL {
        assert_eq!(play(d, 7, Style::Idle).0, Some(Side::Enemy), "{d:?}");
    }
}

#[test]
fn a_heavy_unit_rush_is_not_a_shortcut() {
    let (won, fastest) = wins(Difficulty::Easy, Style::Rush, 10);
    assert!(won <= 3, "won {won}");
    assert!(fastest > 90.0, "a win after {fastest} s");
    assert_eq!(wins(Difficulty::Normal, Style::Rush, 10).0, 0);
}

#[test]
fn playing_well_wins_up_to_hard() {
    assert!(wins(Difficulty::Easy, Style::Patient, 10).0 >= 8);
    assert!(wins(Difficulty::Normal, Style::Patient, 10).0 >= 5);
    assert!(wins(Difficulty::Hard, Style::Patient, 10).0 >= 2);
}

#[test]
#[ignore = "prints a balance table"]
fn balance_report() {
    for d in Difficulty::ALL {
        for style in [Style::Rush, Style::Spam, Style::Sound, Style::Patient] {
            let (mut won, mut lost, mut times, mut ages) = (0, 0, Vec::new(), [0; AGES]);
            for seed in 1..=40 {
                let (w, t, a) = play(d, seed, style);
                if w == Some(Side::Player) {
                    won += 1;
                    times.push(t);
                    ages[a[0]] += 1;
                } else if w.is_some() {
                    lost += 1;
                }
            }
            times.sort_by(f32::total_cmp);
            let pick = |i: usize| times.get(i).map_or(0.0, |t| t / 60.0);
            println!(
                "{d:?} {style:?}: won {won} lost {lost} draw {}; win minutes fastest {:.1} median {:.1}; age at win {ages:?}",
                40 - won - lost, pick(0), pick(times.len() / 2)
            );
        }
    }
}

