mod clipboard;
mod config;
mod formatter;
mod timing;
mod typer;

use anyhow::Result;
use arboard;
use rdev::{listen, Event, EventType, Key};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use clipboard::ClipboardMonitor;
use config::Config;
use typer::Typer;

static STOP_TYPING: AtomicBool = AtomicBool::new(false);
static MANUAL_TRIGGER: AtomicBool = AtomicBool::new(false);

fn main() -> Result<()> {
    println!("Ghost Typer v0.1.0");
    println!("==================");
    println!();

    let config = Config::load()?;
    config.display_info();

    println!("Mode: Manual trigger ONLY");
    println!("Hotkey: Ctrl+Shift+K to start typing");
    println!("Press ESC to stop typing anytime");
    println!("Press Ctrl+C to quit\n");

    let config_clone = config.clone();
    thread::spawn(move || {
        if let Err(e) = listen(move |event| {
            handle_keyboard_event(event, &config_clone)
        }) {
            eprintln!("Error listening to keyboard events: {:?}", e);
        }
    });

    let mut monitor = ClipboardMonitor::new();

    loop {
        if let Some(content) = monitor.check_for_new_content() {
            println!("[Clipboard updated: {} chars - Press Ctrl+Shift+K to type]", content.len());
        }
        
        if MANUAL_TRIGGER.swap(false, Ordering::SeqCst) {
            if let Ok(clipboard_content) = arboard::Clipboard::new().and_then(|mut cb| cb.get_text()) {
                if !clipboard_content.trim().is_empty() {
                    println!("\n[Triggered: {} chars]", clipboard_content.len());
                    
                    let formatted = formatter::format_content(&clipboard_content, &config);
                    
                    STOP_TYPING.store(false, Ordering::SeqCst);
                    
                    println!("Starting in 1 second... (ESC to cancel)");
                    thread::sleep(Duration::from_secs(1));
                    
                    if !STOP_TYPING.load(Ordering::SeqCst) {
                        let mut typer = Typer::new(config.clone());
                        if let Err(e) = typer.type_text(&formatted) {
                            eprintln!("\nError: {}", e);
                        } else {
                            println!("\n[Done! Exiting...]");
                            thread::sleep(Duration::from_secs(1));
                            std::process::exit(0);
                        }
                    } else {
                        println!("\n[Cancelled]");
                    }
                } else {
                    println!("\n[Clipboard empty]");
                }
            } else {
                println!("\n[Cannot read clipboard]");
            }
        }
        
        thread::sleep(Duration::from_millis(100));
    }
}

fn handle_keyboard_event(event: Event, _config: &Config) {
    match event.event_type {
        EventType::KeyPress(key) => {
            if key == Key::Escape {
                STOP_TYPING.store(true, Ordering::SeqCst);
            } else if key == Key::KeyK {
                MANUAL_TRIGGER.store(true, Ordering::SeqCst);
            }
        }
        _ => {}
    }
}
