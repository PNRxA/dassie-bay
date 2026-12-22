use serde::{Deserialize, Serialize};

pub const MINUTES_PER_DAY: u32 = 1440;
pub const DAYS_PER_SEASON: u32 = 10;
/// Game minutes that pass per real second (one day = 24 real minutes).
pub const GAME_MINUTES_PER_SECOND: f32 = 1.0;
/// Hour at which the new day's growth, respawns and dailies happen.
pub const DAWN_HOUR: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Season { Spring, Summer, Autumn, Winter }

impl Season {
    pub const ALL: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
    pub fn name(self) -> &'static str {
        match self { Self::Spring => "Spring", Self::Summer => "Summer", Self::Autumn => "Autumn", Self::Winter => "Winter" }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weather { #[default] Sunny, Cloudy, Rain, Storm, Fog, Snow, Windy, Starfall }

/// Absolute game time: minutes since midnight of year 1, spring 1.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct GameTime(pub f64);

impl Default for GameTime {
    fn default() -> Self { GameTime(8.0 * 60.0) }
}

impl GameTime {
    /// Days since the start (0-based). Rolls over at midnight.
    pub fn day_index(self) -> u32 { (self.0 / MINUTES_PER_DAY as f64) as u32 }
    pub fn minute_of_day(self) -> u32 { (self.0 % MINUTES_PER_DAY as f64) as u32 }
    pub fn hour(self) -> u32 { self.minute_of_day() / 60 }
    pub fn season(self) -> Season { Season::ALL[(self.day_index() / DAYS_PER_SEASON % 4) as usize] }
    /// 1-based day of the season.
    pub fn day_of_season(self) -> u32 { self.day_index() % DAYS_PER_SEASON + 1 }
    pub fn year(self) -> u32 { self.day_index() / (DAYS_PER_SEASON * 4) + 1 }
}

/// Inclusive-exclusive hour window that may wrap midnight, e.g. (20, 4). (0, 24) is all day.
pub fn hour_in(window: (u32, u32), hour: u32) -> bool {
    let (a, b) = window;
    if a <= b { hour >= a && hour < b } else { hour >= a || hour < b }
}
