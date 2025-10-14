use arboard::Clipboard;

pub struct ClipboardMonitor {
    clipboard: Clipboard,
    last_content: String,
}

impl ClipboardMonitor {
    pub fn new() -> Self {
        Self {
            clipboard: Clipboard::new().expect("Failed to initialize clipboard"),
            last_content: String::new(),
        }
    }

    pub fn check_for_new_content(&mut self) -> Option<String> {
        if let Ok(content) = self.clipboard.get_text() {
            if content != self.last_content && !content.is_empty() {
                self.last_content = content.clone();
                return Some(content);
            }
        }
        None
    }
}
