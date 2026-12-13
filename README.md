# My first Rust-Project

## Usage

```
cargo run -p terminal_app
```

The board is drawn with emoji cells, each 2 display columns wide. The largest
playable board is therefore half your terminal width (capped at 500): 40 cells
on an 80-column terminal, 100 on a 200-column one. The size prompt shows the
limit that applies to your terminal.

# Bugs:
- Pressing enter does not continue to the next screen
  - You have to give a char. Exp: press a and than ENTER

## License

MIT — see [LICENSE](LICENSE).

