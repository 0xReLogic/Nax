use rand::Rng;
use crate::config::Config;

#[allow(dead_code)]
pub struct TimingCalculator {
    config: Config,
    chars_typed: usize,
}

#[allow(dead_code)]
impl TimingCalculator {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            chars_typed: 0,
        }
    }

    pub fn get_delay_for_char(&mut self, c: char) -> u64 {
        self.chars_typed += 1;
        
        let mut rng = rand::thread_rng();
        
        let base_delay = if self.chars_typed <= self.config.slow_phase_duration_chars {
            rng.gen_range(
                self.config.slow_phase_min_delay_ms..=self.config.slow_phase_max_delay_ms
            )
        } else if self.chars_typed <= self.config.slow_phase_duration_chars + self.config.medium_phase_duration_chars {
            rng.gen_range(
                self.config.medium_phase_min_delay_ms..=self.config.medium_phase_max_delay_ms
            )
        } else {
            rng.gen_range(
                self.config.fast_phase_min_delay_ms..=self.config.fast_phase_max_delay_ms
            )
        };

        let extra_delay = match c {
            '\n' => self.config.newline_delay_ms,
            ';' | '{' | '}' | '(' | ')' | '[' | ']' => self.config.special_char_delay_ms,
            _ => 0,
        };

        base_delay + extra_delay
    }
}
