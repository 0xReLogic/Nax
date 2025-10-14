use anyhow::Result;
use enigo::{Enigo, Key, Keyboard, Settings};
use rand::Rng;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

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
        
        println!("Typing {} characters (human-like speed: 120-180ms per char)...", total_chars);
        
        let mut rng = rand::thread_rng();
        
        for (idx, &c) in chars.iter().enumerate() {
            if STOP_TYPING.load(Ordering::SeqCst) {
                println!("\n[Stopped by user at {} chars]", idx);
                return Ok(());
            }

            if idx % 50 == 0 && idx > 0 {
                let progress = (idx as f64 / total_chars as f64 * 100.0) as u32;
                print!("\rProgress: {}/{} ({}%)", idx, total_chars, progress);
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
            
            // Human-like delay: random 120-180ms per character
            let delay = rng.gen_range(120..=180);
            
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

        println!("\rProgress: {}/{} (100%) - Complete!", total_chars, total_chars);
        
        Ok(())
    }
}
