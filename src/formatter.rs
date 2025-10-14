use regex::Regex;
use std::process::Command;
use which::which;

use crate::config::Config;

#[derive(Debug, PartialEq)]
enum CodeLanguage {
    JavaScript,
    TypeScript,
    Python,
    Rust,
    Go,
    Java,
    CSharp,
    Unknown,
}

pub fn format_content(content: &str, config: &Config) -> String {
    if !config.enable_formatting {
        return content.to_string();
    }

    let language = detect_language(content);
    
    match language {
        CodeLanguage::JavaScript | CodeLanguage::TypeScript => {
            if config.prettier_enabled {
                format_with_prettier(content, &language).unwrap_or_else(|| content.to_string())
            } else {
                content.to_string()
            }
        }
        CodeLanguage::Python => {
            if config.black_enabled {
                format_with_black(content).unwrap_or_else(|| content.to_string())
            } else {
                content.to_string()
            }
        }
        CodeLanguage::Rust => {
            if config.rustfmt_enabled {
                format_with_rustfmt(content).unwrap_or_else(|| content.to_string())
            } else {
                content.to_string()
            }
        }
        CodeLanguage::Go => {
            format_with_gofmt(content).unwrap_or_else(|| content.to_string())
        }
        _ => content.to_string(),
    }
}

fn detect_language(content: &str) -> CodeLanguage {
    let js_patterns = [
        r"function\s+\w+\s*\(",
        r"const\s+\w+\s*=",
        r"let\s+\w+\s*=",
        r"var\s+\w+\s*=",
        r"=>\s*\{",
        r"console\.log",
    ];

    let ts_patterns = [
        r":\s*(string|number|boolean|any)\s*[;=]",
        r"interface\s+\w+\s*\{",
        r"type\s+\w+\s*=",
    ];

    let python_patterns = [
        r"def\s+\w+\s*\(",
        r"class\s+\w+\s*:",
        r"import\s+\w+",
        r"from\s+\w+\s+import",
        r"if\s+__name__\s*==",
        r":\s*$",
    ];

    let rust_patterns = [
        r"fn\s+\w+\s*\(",
        r"let\s+mut\s+",
        r"impl\s+",
        r"use\s+.*::",
        r"pub\s+fn",
        r"&str",
        r"Result<",
    ];

    let go_patterns = [
        r"func\s+\w+\s*\(",
        r"package\s+\w+",
        r"import\s+\(",
        r":=\s*",
    ];

    let java_patterns = [
        r"public\s+class",
        r"private\s+\w+\s+\w+;",
        r"System\.out\.println",
    ];

    let csharp_patterns = [
        r"namespace\s+\w+",
        r"using\s+System",
        r"public\s+class",
    ];

    for pattern in &ts_patterns {
        if Regex::new(pattern).unwrap().is_match(content) {
            return CodeLanguage::TypeScript;
        }
    }

    for pattern in &js_patterns {
        if Regex::new(pattern).unwrap().is_match(content) {
            return CodeLanguage::JavaScript;
        }
    }

    for pattern in &python_patterns {
        if Regex::new(pattern).unwrap().is_match(content) {
            return CodeLanguage::Python;
        }
    }

    for pattern in &rust_patterns {
        if Regex::new(pattern).unwrap().is_match(content) {
            return CodeLanguage::Rust;
        }
    }

    for pattern in &go_patterns {
        if Regex::new(pattern).unwrap().is_match(content) {
            return CodeLanguage::Go;
        }
    }

    for pattern in &java_patterns {
        if Regex::new(pattern).unwrap().is_match(content) {
            return CodeLanguage::Java;
        }
    }

    for pattern in &csharp_patterns {
        if Regex::new(pattern).unwrap().is_match(content) {
            return CodeLanguage::CSharp;
        }
    }

    CodeLanguage::Unknown
}

fn format_with_prettier(content: &str, language: &CodeLanguage) -> Option<String> {
    if which("prettier").is_err() {
        println!("  Prettier not found, skipping formatting");
        return None;
    }

    let parser = match language {
        CodeLanguage::JavaScript => "babel",
        CodeLanguage::TypeScript => "typescript",
        _ => return None,
    };

    let mut output = Command::new("prettier")
        .arg("--parser")
        .arg(parser)
        .arg("--stdin-filepath")
        .arg("file.js")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;

    use std::io::Write;
    if let Some(mut stdin) = output.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
        drop(stdin);
    }

    let result = output.wait_with_output().ok()?;
    
    if result.status.success() {
        String::from_utf8(result.stdout).ok()
    } else {
        None
    }
}

fn format_with_black(content: &str) -> Option<String> {
    if which("black").is_err() {
        println!("  Black not found, skipping formatting");
        return None;
    }

    let mut output = Command::new("black")
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;

    use std::io::Write;
    if let Some(mut stdin) = output.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
        drop(stdin);
    }

    let result = output.wait_with_output().ok()?;
    
    if result.status.success() {
        String::from_utf8(result.stdout).ok()
    } else {
        None
    }
}

fn format_with_rustfmt(content: &str) -> Option<String> {
    if which("rustfmt").is_err() {
        println!("  rustfmt not found, skipping formatting");
        return None;
    }

    let mut output = Command::new("rustfmt")
        .arg("--emit=stdout")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;

    use std::io::Write;
    if let Some(mut stdin) = output.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
        drop(stdin);
    }

    let result = output.wait_with_output().ok()?;
    
    if result.status.success() {
        String::from_utf8(result.stdout).ok()
    } else {
        None
    }
}

fn format_with_gofmt(content: &str) -> Option<String> {
    if which("gofmt").is_err() {
        println!("  gofmt not found, skipping formatting");
        return None;
    }

    let mut output = Command::new("gofmt")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;

    use std::io::Write;
    if let Some(mut stdin) = output.stdin.take() {
        let _ = stdin.write_all(content.as_bytes());
        drop(stdin);
    }

    let result = output.wait_with_output().ok()?;
    
    if result.status.success() {
        String::from_utf8(result.stdout).ok()
    } else {
        None
    }
}
