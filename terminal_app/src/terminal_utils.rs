use text_to_ascii_art::to_art;
use game_of_life_logic as gol;

// Each cell is drawn as one emoji, which occupies 2 display columns.
pub const CELL_COLUMNS: usize = 2;
pub const MIN_BOARD_SIZE: usize = 2;
pub const MAX_BOARD_SIZE: usize = 500;

// Largest board that renders one row per line in a terminal `columns` wide.
pub fn max_board_size(columns: usize) -> usize {
    (columns / CELL_COLUMNS).clamp(MIN_BOARD_SIZE, MAX_BOARD_SIZE)
}

// Terminal width in columns; falls back to COLUMNS and then 80 when stdout
// is not a terminal (pipes, CI), where ioctl reports nothing.
pub fn terminal_columns() -> usize {
    let from_ioctl = terminal_size::terminal_size().map(|(width, _)| width.0 as usize);
    let from_env = std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok());
    from_ioctl.or(from_env).unwrap_or(80)
}

// Function to print the board in the terminal, using the Grid library
pub fn get_grid_string(game: &gol::GameOfLife) -> String {
    let mut result = String::new();
    for row in game.board.iter() {
        for &cell in row.iter() {
            if cell {
                result.push('🟩');
            } else {
                result.push('⬜');
            }
        }
        result.push('\n');
    }
    result
}

// Function to print a headline as ASCII art with text_to_ascii_art
pub fn print_headline(headline: &str) {
    let ascii_art = to_art(headline.to_string(), "standard", 0, 1, 0);
    match ascii_art {
        Ok(art) => println!("{}", art),
        Err(e) => eprintln!("Error while converting to ASCII art: {}", e),
    }
}

// Function that allows the user to create a custom board with x and o's
pub fn user_creates_custom_board(size: usize) -> Vec<Vec<bool>> {
    println!("Please enter {} characters for each row. Use 'x' for a living cell and 'o' for a dead cell.", size);
    println!("You will have to enter {} rows. EXAMPLE: 'ooooo' ENTER 'oxxxo' ENTER 'ooooo' ENTER", size);
    read_custom_board(&mut crate::prompt::stdin_lines(), size)
}

// Reads exactly `size` rows, one line per row, from `lines`.
// Reading whole lines (instead of whitespace-delimited tokens) keeps spaces
// inside a row and lets a blank line stand for an all-dead row, so the board
// the user typed is the board that is played. Missing rows stay dead.
fn read_custom_board<I: Iterator<Item = String>>(lines: &mut I, size: usize) -> Vec<Vec<bool>> {
    let mut board = vec![vec![false; size]; size];
    for row in board.iter_mut() {
        let line = lines.next().unwrap_or_default();
        *row = parse_custom_row(line.trim_end(), size);
    }
    board
}

// Turns one raw input row into a board row: 'x' is alive, anything else is dead.
// Rows shorter than the board are padded with dead cells; extra characters are ignored.
fn parse_custom_row(row: &str, size: usize) -> Vec<bool> {
    let mut cells = vec![false; size];
    for (j, c) in row.chars().take(size).enumerate() {
        cells[j] = c == 'x';
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_grid_string_only_borrows_the_game() {
        let mut game = gol::create_game(2);
        game.insert_cell(0, 1).unwrap();

        let rendered = get_grid_string(&game);

        // Rendering must not consume the game: we still own it afterwards.
        assert_eq!(game.board.len(), 2);
        assert!(game.board[0][1]);

        let lines: Vec<&str> = rendered.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "⬜🟩");
    }

    #[test]
    fn max_board_size_fits_half_the_terminal_width() {
        // Every cell is one emoji = 2 display columns.
        assert_eq!(max_board_size(80), 40);
        assert_eq!(max_board_size(200), 100);
        assert_eq!(max_board_size(500), 250);
    }

    #[test]
    fn max_board_size_clamps_to_the_supported_range() {
        // Too narrow terminals still get the smallest playable board.
        assert_eq!(max_board_size(1), MIN_BOARD_SIZE);
        assert_eq!(max_board_size(0), MIN_BOARD_SIZE);
        // Wide terminals never exceed the documented maximum.
        assert_eq!(max_board_size(4000), MAX_BOARD_SIZE);
    }

    #[test]
    fn a_board_of_maximum_selectable_size_fits_the_terminal() {
        let columns = 80;
        let mut game = gol::create_game(max_board_size(columns));
        game.use_random_board(max_board_size(columns));

        let widest_line = get_grid_string(&game)
            .lines()
            .map(|line| line.chars().count())
            .max()
            .unwrap();

        assert!(widest_line * CELL_COLUMNS <= columns);
    }

    #[test]
    fn parse_custom_row_marks_only_x_as_alive() {
        assert_eq!(parse_custom_row("oxx", 3), vec![false, true, true]);
        // Anything that is not 'x' counts as dead, matching the prompt.
        assert_eq!(parse_custom_row("Xx.", 3), vec![false, true, false]);
    }

    #[test]
    fn parse_custom_row_pads_short_rows() {
        assert_eq!(parse_custom_row("x", 3), vec![true, false, false]);
        assert_eq!(parse_custom_row("", 2), vec![false, false]);
    }

    #[test]
    fn parse_custom_row_truncates_overlong_rows_without_panicking() {
        assert_eq!(parse_custom_row("xxxxx", 3), vec![true, true, true]);
    }

    fn board_from(rows: &[&str], size: usize) -> Vec<Vec<bool>> {
        let mut lines = rows.iter().map(|row| row.to_string());
        read_custom_board(&mut lines, size)
    }

    #[test]
    fn read_custom_board_reads_one_line_per_row() {
        // `x o o` is a single row: the spaces belong to that row instead of
        // being split into extra rows.
        let board = board_from(&["x o o", "ooo", "x x x"], 3);
        assert_eq!(board.len(), 3);
        assert_eq!(board[0], vec![true, false, false]);
        assert_eq!(board[1], vec![false, false, false]);
        assert_eq!(board[2], vec![true, false, true]);
    }

    #[test]
    fn read_custom_board_keeps_blank_rows_in_place() {
        // A blank line is an all-dead row and must not shift the rows below it.
        let board = board_from(&["", "x", "xx"], 3);
        assert_eq!(board[0], vec![false, false, false]);
        assert_eq!(board[1], vec![true, false, false]);
        assert_eq!(board[2], vec![true, true, false]);
    }

    #[test]
    fn read_custom_board_pads_short_input_with_dead_rows() {
        // EOF before `size` rows: the remaining rows stay dead instead of
        // panicking or dropping rows.
        let board = board_from(&["x"], 3);
        assert_eq!(board.len(), 3);
        assert_eq!(board[0], vec![true, false, false]);
        assert_eq!(board[1], vec![false, false, false]);
        assert_eq!(board[2], vec![false, false, false]);
    }
}
