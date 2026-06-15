# cli-typing

A minimal terminal-based typing speed test built with Rust and [ratatui](https://github.com/ratatui-org/ratatui).

## Features

- **Two modes**: type literary passages or random words
- **Timed tests**: 15s / 30s / 60s countdown
- **Live stats**: WPM, raw WPM, accuracy, and progress gauge
- **Results screen**: detailed breakdown after each session
- **Config persistence**: settings saved to `~/.config/cli-typing/config.json`

## Usage

```bash
cargo run
```

### Controls

| Key            | Action                 |
| -------------- | ---------------------- |
| `↑/↓` or `j/k` | Navigate menu          |
| `←/→` or `h/l` | Change value           |
| `Enter`        | Start typing           |
| `Backspace`    | Undo character         |
| `Tab`          | Restart with new text  |
| `r`            | Retry (results screen) |
| `Esc`          | Quit / back to menu    |

## Build

```bash
cargo build --release
./target/release/cli-typing
```

## Project Structure

```
src/
├── main.rs       # Terminal setup and entry point
├── app.rs        # App state, event loop, screen transitions
├── config.rs     # Config persistence
├── stats.rs      # WPM and accuracy calculations
├── typing/       # Typing engine and word lists
└── ui/           # TUI screens (menu, typing, results)
```

## License

MIT
