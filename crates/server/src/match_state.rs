//! Match flow: warmup -> bus -> in progress -> ended.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchPhase {
    Warmup,
    Bus,
    InProgress,
    Ended,
}

impl MatchPhase {
    pub fn as_int(self) -> u32 {
        match self {
            Self::Warmup => 0,
            Self::Bus => 1,
            Self::InProgress => 2,
            Self::Ended => 3,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MatchState {
    pub phase: MatchPhase,
    pub elapsed_seconds: f32,
    pub warmup_seconds: f32,
    pub bus_seconds: f32,
    pub match_seconds: f32,
    pub storm_radius: f32,
    pub storm_damage_per_second: f32,
    pub alive_players: u32,
    pub total_players: u32,
    pub winner: Option<u32>,
}

impl Default for MatchState {
    fn default() -> Self {
        Self {
            phase: MatchPhase::Warmup,
            elapsed_seconds: 0.0,
            warmup_seconds: 10.0,
            bus_seconds: 5.0,
            match_seconds: 120.0,
            storm_radius: 8000.0,
            storm_damage_per_second: 5.0,
            alive_players: 1,
            total_players: 1,
            winner: None,
        }
    }
}

impl MatchState {
    /// Advances the clock. Returns true when the phase changed.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.elapsed_seconds += dt;
        let previous = self.phase;

        self.phase = match self.phase {
            MatchPhase::Warmup if self.elapsed_seconds >= self.warmup_seconds => MatchPhase::Bus,
            MatchPhase::Bus
                if self.elapsed_seconds >= self.warmup_seconds + self.bus_seconds =>
            {
                MatchPhase::InProgress
            }
            MatchPhase::InProgress
                if self.elapsed_seconds
                    >= self.warmup_seconds + self.bus_seconds + self.match_seconds
                    || self.alive_players == 0
                    || (self.total_players > 1 && self.alive_players <= 1) =>
            {
                MatchPhase::Ended
            }
            other => other,
        };

        if self.phase == MatchPhase::InProgress {
            let progress = ((self.elapsed_seconds - self.warmup_seconds - self.bus_seconds)
                / self.match_seconds)
                .clamp(0.0, 1.0);
            self.storm_radius = 8000.0 - 7500.0 * progress;
        }

        self.phase != previous
    }

    /// Damage dealt to players outside the safe zone over `dt` seconds.
    pub fn storm_damage(&self, dt: f32) -> f32 {
        if self.phase == MatchPhase::InProgress {
            self.storm_damage_per_second * dt
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_flow_warmup_bus_progress_end() {
        let mut state = MatchState {
            warmup_seconds: 0.1,
            bus_seconds: 0.1,
            match_seconds: 0.2,
            ..Default::default()
        };

        assert_eq!(state.phase, MatchPhase::Warmup);
        assert!(state.tick(0.1));
        assert_eq!(state.phase, MatchPhase::Bus);
        assert!(state.tick(0.1));
        assert_eq!(state.phase, MatchPhase::InProgress);
        state.tick(0.05);
        assert_eq!(state.phase, MatchPhase::InProgress);
        assert!(state.storm_radius < 8000.0);
        assert!(state.storm_damage(0.5) > 0.0);
        assert!(state.tick(0.2));
        assert_eq!(state.phase, MatchPhase::Ended);
        assert_eq!(state.storm_damage(0.5), 0.0);
    }

    #[test]
    fn last_player_standing_ends_the_match() {
        let mut state = MatchState {
            warmup_seconds: 0.0,
            bus_seconds: 0.0,
            alive_players: 1,
            ..Default::default()
        };
        state.tick(0.1); // Warmup -> Bus
        state.tick(0.1); // Bus -> InProgress
        assert_eq!(state.phase, MatchPhase::InProgress);
        state.alive_players = 0;
        assert!(state.tick(0.1));
        assert_eq!(state.phase, MatchPhase::Ended);
    }
}
