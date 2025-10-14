use anyhow::Result;
use enigo::{Enigo, Key, Keyboard, Settings};
use rand::Rng;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use crate::STOP_TYPING;

pub struct Typer {
    enigo: Enigo,
}

impl Typer {
    pub fn new(_config: crate::config::Config) -> Self {
        let settings = Settings::default();
        Self {
            enigo: Enigo::new(&settings).expect("Failed to initialize Enigo"),
        }
    }

    pub fn type_text(&mut self, text: &str) -> Result<()> {
        use std::io::{self, Write};
        
        let text_trimmed = text.trim_end();
        let chars: Vec<char> = text_trimmed.chars().collect();
        let total_chars = chars.len();
        
        println!("Typing {} characters (starting at 70 WPM, increasing 20 WPM every 5s)...", total_chars);
        
        let mut rng = rand::thread_rng();
        let start_time = Instant::now();
        
        for (idx, &c) in chars.iter().enumerate() {
            if STOP_TYPING.load(Ordering::SeqCst) {
                println!("\n[Stopped by user at {} chars]", idx);
                return Ok(());
            }

            if idx % 50 == 0 && idx > 0 {
                let progress = (idx as f64 / total_chars as f64 * 100.0) as u32;
                let elapsed_secs = start_time.elapsed().as_secs();
                let current_wpm = 70 + (elapsed_secs / 5) * 20;
                print!("\rProgress: {}/{} ({}%) - Speed: {} WPM", idx, total_chars, progress, current_wpm);
                io::stdout().flush().ok();
            }

            // Type character
            match c {
                '\n' => {
                    self.enigo.key(Key::Return, enigo::Direction::Click)?;
                    thread::sleep(Duration::from_millis(5));
                    // Press Home to bypass IDE auto-indent
                    self.enigo.key(Key::Home, enigo::Direction::Click)?;
                    thread::sleep(Duration::from_millis(5));
                }
                '\t' => {
                    self.enigo.text("    ")?;
                }
                _ => {
                    self.enigo.text(&c.to_string())?;
                }
            }
            
            // Check again AFTER typing character (faster stop response)
            if STOP_TYPING.load(Ordering::SeqCst) {
                println!("\n[Stopped by user at {} chars]", idx + 1);
                return Ok(());
            }
            
            // Calculate current WPM based on elapsed time
            // Start: 70 WPM, increase 20 WPM every 5 seconds
            let elapsed_secs = start_time.elapsed().as_secs();
            let speed_increase = (elapsed_secs / 5) * 20;
            let current_wpm = 70 + speed_increase;
            
            // WPM to ms per char: WPM * 5 = CPM, 60000ms / CPM = ms per char
            let base_delay = 60000 / (current_wpm * 5);
            
            // Add ±20% randomness for natural feel
            let variance = (base_delay as f64 * 0.2) as u64;
            let min_delay = base_delay.saturating_sub(variance);
            let max_delay = base_delay + variance;
            let delay = rng.gen_range(min_delay..=max_delay);
            
            // Split sleep into small chunks for faster stop response
            let chunks = delay / 20; // ~20ms chunks
            for _ in 0..chunks {
                if STOP_TYPING.load(Ordering::SeqCst) {
                    println!("\n[Stopped by user at {} chars]", idx + 1);
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(20));
            }
        }

        let final_wpm = 70 + (start_time.elapsed().as_secs() / 5) * 20;
        println!("\rProgress: {}/{} (100%) - Complete! Final speed: {} WPM", total_chars, total_chars, final_wpm);
        
        Ok(())
    }
}
