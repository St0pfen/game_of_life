use game_of_life_logic::create_game;

/// A glider on a 6x6 torus walks across the wrapping board and is back at its
/// starting orientation after 24 generations, so the game enters a cycle of
/// period 24.
fn glider_on_6x6() -> Vec<Vec<bool>> {
    vec![
        vec![false, false, false, false, false, false],
        vec![false, false, true, false, false, false],
        vec![false, false, false, true, false, false],
        vec![false, true, true, true, false, false],
        vec![false, false, false, false, false, false],
        vec![false, false, false, false, false, false],
    ]
}

/// Runs the game until `check_stuck` reports a loop, ignoring the generation
/// cap by passing a cap far beyond the run.
fn first_detected_loop(generations: usize, max_generation: usize) -> Option<usize> {
    let mut game = create_game(6);
    game.use_custom_board(glider_on_6x6()).unwrap();

    for generation in 1..=generations {
        game.update_game();
        if game.check_stuck(generation, max_generation) {
            return Some(generation);
        }
    }
    None
}

#[test]
fn check_stuck_detects_oscillators_with_a_period_longer_than_three() {
    // The glider leaves its start orientation after the first update, so the
    // first two recorded states that match are generation 1 and generation 25
    // (period 24). The four-entry history of the bug report never got that far.
    assert_eq!(first_detected_loop(120, 100_000), Some(25));
}

#[test]
fn detected_cycle_length_reports_the_period_of_the_loop() {
    let mut game = create_game(6);
    game.use_custom_board(glider_on_6x6()).unwrap();

    for _ in 0..48 {
        game.update_game();
    }

    assert!(game.check_stuck(48, 100_000));
    assert_eq!(game.detected_cycle_length(), Some(24));
}

#[test]
fn use_random_board_drops_the_history_of_the_previous_board() {
    let mut game = create_game(6);
    game.use_custom_board(glider_on_6x6()).unwrap();
    for _ in 0..30 {
        game.update_game();
    }

    game.use_random_board(6);

    assert!(game.game_history.is_empty());
    assert_eq!(game.detected_cycle_length(), None);
}

#[test]
fn check_stuck_does_not_confuse_the_generation_cap_with_a_loop() {
    // Same board, but the cap is hit long before the 24-generation period
    // repeats: the run must stop at the cap and not report a loop earlier.
    assert_eq!(first_detected_loop(10, 100_000), None);
}