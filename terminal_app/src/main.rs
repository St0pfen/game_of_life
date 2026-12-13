use game_of_life_logic as gol;
use std::process::ExitCode;
use clearscreen::clear;
use text_io::scan;

mod prompt;
mod terminal_utils;
use terminal_utils as tu;

fn main() -> ExitCode {
    loop {
        main_menu();
        let _ = clear();
        let size = match select_size() {
            Some(size) => size,
            None => return no_input(),
        };
        let _ = clear();
        let sleep_time_in_millis = match select_sleep_time() {
            Some(sleep_time_in_millis) => sleep_time_in_millis,
            None => return no_input(),
        };
        let _ = clear();
        let max_generation = match select_max_generation() {
            Some(max_generation) => max_generation,
            None => return no_input(),
        };
        let use_custom_board = select_board();
        let _ = clear();
        let mut game = gol::create_game(1);
        if use_custom_board {
            let board_from_user = tu::user_creates_custom_board(size);
            if let Err(error) = game.use_custom_board(board_from_user) {
                println!("{}", error);
                continue;
            }
            let _ = clear();
        } else {
            game.use_random_board(size);
        }
        game_loop(game, sleep_time_in_millis, max_generation);
        let _ = clear();
        println!("Do you want to play again? (y/n)");
        let input: String;
        scan!("{}", input);
        if input != "y" {
            break;
        }
    }
    tu::print_headline("Thanks for playing!");
    ExitCode::SUCCESS
}

fn no_input() -> ExitCode {
    println!("\nNo input available, exiting.");
    ExitCode::FAILURE
}

fn main_menu() {
    tu::print_headline("Game of Life");
    println!("In your terminal!");
    //wait for user input
    println!("Press enter to start the game");
    let mut garbage = String::new();
    std::io::stdin().read_line(&mut garbage).unwrap();
}

fn select_size() -> Option<usize> {
    tu::print_headline("Select board size");
    let columns = tu::terminal_columns();
    let max = tu::max_board_size(columns);
    if max < tu::MAX_BOARD_SIZE {
        println!(
            "Your terminal is {} columns wide, so each board row may be at most {} cells.",
            columns, max
        );
    }
    prompt::ask_number(
        &mut prompt::stdin_lines(),
        &mut std::io::stdout(),
        &format!("Please enter the size of the board (2-{}): ", max),
        2..=max,
        &format!("Please enter a value between 2 and {}.", max),
    )
}

fn select_sleep_time() -> Option<usize> {
    tu::print_headline("Select sleep time");
    prompt::ask_number(
        &mut prompt::stdin_lines(),
        &mut std::io::stdout(),
        "Please enter the sleep time in milliseconds (1-1000): ",
        1..=1000,
        "Please enter a value between 1 and 1000.",
    )
}

fn select_max_generation() -> Option<usize> {
    tu::print_headline("Select max generation");
    prompt::ask_number(
        &mut prompt::stdin_lines(),
        &mut std::io::stdout(),
        "Please enter the max generation (1-1000): ",
        1..=1000,
        "Please enter a value between 1 and 1000.",
    )
}

fn select_board() -> bool {
    tu::print_headline("Select board");
    println!("Do you want to create a custom board? (y/n)");
    let input: String;
    scan!("{}", input);
    return input == "y";
}

fn game_loop(mut game: gol::GameOfLife, sleep_time_in_millis: usize, max_generation: usize) {
    let mut end = false;
    let mut current_generation = 0;
    let mut detected_cycle = None;
    while !end {
        let grid_string = tu::get_grid_string(&game);
        println!("{}", grid_string);
        std::thread::sleep(std::time::Duration::from_millis(sleep_time_in_millis as u64));
        game.update_game();
        current_generation += 1;
        detected_cycle = game.detected_cycle_length();
        end = game.check_stuck(current_generation, max_generation);
        let _ = clear();
    }

    match detected_cycle {
        Some(cycle) => {
            tu::print_headline("Loop detected!");
            println!("The board repeats every {} generations.", cycle);
        }
        None => tu::print_headline("Game over!"),
    }
    println!("The game has ended after {} generations.", current_generation);
    println!("Last board:");
    let grid_string = tu::get_grid_string(&game);
    println!("{}", grid_string);
    println!("Press enter to return to continue.");
    let mut garbage = String::new();
    std::io::stdin().read_line(&mut garbage).unwrap();
}