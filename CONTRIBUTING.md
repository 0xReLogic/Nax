# Contributing to Ghost Typer

Thank you for considering contributing to Ghost Typer!

## Development Setup

1. Clone the repository
2. Install Rust: https://rustup.rs/
3. Build: `cargo build`
4. Run tests: `cargo test`
5. Check code: `cargo clippy`
6. Format: `cargo fmt`

## Code Style

- Follow Rust standard style (enforced by `rustfmt`)
- Write descriptive comments for complex logic
- Add doc comments for public APIs
- Keep functions focused and small

## Adding New Features

### New Language Support

To add support for a new programming language:

1. Add patterns to `detect_language()` in `src/formatter.rs`
2. Add formatter function (e.g., `format_with_xyz()`)
3. Add config option in `src/config.rs`
4. Update README with new language support

### New Typing Patterns

To add new typing behavior:

1. Modify `src/timing.rs` for timing algorithms
2. Update `src/typer.rs` for character handling
3. Add config options in `src/config.rs`
4. Document in README

## Testing

### Manual Testing

1. Test basic text typing
2. Test with each supported language
3. Test emergency stop (ESC)
4. Test with and without formatters
5. Test hotkey detection

### Automated Tests

```bash
cargo test
```

## Submitting Changes

1. Create a new branch
2. Make your changes
3. Run `cargo fmt` and `cargo clippy`
4. Test thoroughly
5. Update documentation
6. Submit pull request

## Code Review

All contributions will be reviewed for:

- Code quality and style
- Functionality and correctness
- Documentation completeness
- Test coverage
- Performance implications

## Bug Reports

When reporting bugs, include:

- Operating system and version
- Rust version (`rustc --version`)
- Steps to reproduce
- Expected vs actual behavior
- Console output/error messages

## Feature Requests

When requesting features:

- Describe the use case
- Explain expected behavior
- Consider implementation complexity
- Think about config/customization needs

## Questions

Feel free to open an issue for questions or discussions.

Thank you for contributing!
