//! Time, weather and the work of a new day at 05:00.
use crate::game::*;
use crate::social;
use dassie_shared::*;
use rand::Rng;

const DAWN: f64 = (DAWN_HOUR * 60) as f64;
const DAY: f64 = MINUTES_PER_DAY as f64;
/// Clock message interval.
const SYNC_TICKS: u64 = 5 * TICK_HZ as u64;

/// Counts 05:00s rather than midnights.
pub fn dawn_index(t: f64) -> i64 { ((t - DAWN) / DAY).floor() as i64 }

/// The day by which things are done once or grow: turns at 05:00, never negative.
pub fn today(g: &Game) -> u32 { dawn_index(g.world.time).clamp(0, u32::MAX as i64) as u32 }

pub fn tick(g: &mut Game) {
    let before = dawn_index(g.world.time);
    let hour = g.time().hour();
    g.world.time += (GAME_MINUTES_PER_SECOND * TICK_DT) as f64;
    if dawn_index(g.world.time) != before { new_day(g); return; }
    if g.time().hour() != hour || g.tick.is_multiple_of(SYNC_TICKS) { sync(g); }
}

pub fn message(g: &Game) -> ServerMsg {
    ServerMsg::Clock { time: g.world.time, weather: g.world.weather, festival: social::festivals::current(g) }
}
pub fn sync(g: &Game) { g.send_all(message(g)); }

pub fn skip_to_dawn(g: &mut Game) {
    // An hour past dawn, so everyone wakes to daylight.
    g.world.time = (dawn_index(g.world.time) + 1) as f64 * DAY + DAWN + 60.0;
    new_day(g);
}

pub fn is_wet(w: Weather) -> bool { matches!(w, Weather::Rain | Weather::Storm) }

fn new_day(g: &mut Game) {
    let slept_wet = is_wet(g.world.weather);
    g.world.weather = g.world.weather_tomorrow;
    g.world.weather_tomorrow = roll(g, GameTime(g.world.time + DAY));
    super::farming::new_day(g, slept_wet);
    super::gathering::new_day(g);
    super::spawning::new_day(g);
    social::on_new_day(g);
    for p in g.player_ids() { g.emit(p, GameEvent::DayStarted); }
    g.save_now = true;
    sync(g);
}

/// Weather for the day containing `t`. Festival days are always kind.
fn roll(g: &mut Game, t: GameTime) -> Weather {
    use Weather::*;
    let season = t.season();
    if g.c.festivals.values().any(|f| f.season == season && f.day == t.day_of_season()) {
        return if season == Season::Winter { Snow } else { Sunny };
    }
    let table: &[(Weather, u32)] = match season {
        Season::Spring => &[(Sunny, 42), (Cloudy, 14), (Rain, 22), (Storm, 2), (Fog, 6), (Windy, 10), (Starfall, 4)],
        Season::Summer => &[(Sunny, 58), (Cloudy, 10), (Rain, 10), (Storm, 9), (Windy, 7), (Starfall, 6)],
        Season::Autumn => &[(Sunny, 34), (Cloudy, 16), (Rain, 19), (Storm, 5), (Fog, 11), (Windy, 11), (Starfall, 4)],
        Season::Winter => &[(Sunny, 26), (Cloudy, 15), (Snow, 40), (Fog, 7), (Windy, 6), (Starfall, 6)],
    };
    let mut n = g.rng.random_range(0..table.iter().map(|t| t.1).sum::<u32>());
    for (w, k) in table {
        if n < *k { return *w; }
        n -= k;
    }
    Sunny
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn day_rolls_over_at_five_with_yesterdays_forecast() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Ada");
        g.world.weather_tomorrow = Weather::Fog;
        g.world.time = DAY + DAWN - 0.01;
        drain(&mut rx);
        run(&mut g, 2);
        assert_eq!(g.world.weather, Weather::Fog);
        assert!(g.save_now);
        assert!(drain(&mut rx).iter().any(|m| matches!(m, ServerMsg::Clock { weather: Weather::Fog, .. })));
        assert!(g.players.contains_key(&p));
    }

    #[test]
    fn sleeping_goes_to_the_next_dawn_only() {
        for (from, to) in [(22 * 60, 1440 + 360), (1440 + 60, 1440 + 360), (1440 + 301, 2880 + 360)] {
            let mut g = game();
            g.world.time = from as f64;
            g.skip_to_dawn();
            assert_eq!(g.world.time, to as f64);
        }
    }

    #[test]
    fn world_pauses_when_empty() {
        let mut g = game();
        let t = g.world.time;
        run(&mut g, 100);
        assert_eq!(g.world.time, t);
    }

    #[test]
    fn weather_fits_the_season() {
        let mut g = game();
        for d in 0..400 {
            let t = GameTime(d as f64 * DAY + 600.0);
            let w = roll(&mut g, t);
            assert_eq!(w == Weather::Snow, w == Weather::Snow && t.season() == Season::Winter);
            assert!(!(is_wet(w) && t.season() == Season::Winter));
        }
    }
}
