use game_of_life_logic::create_game;

#[test]
fn all_live_two_by_two_survives() {
    let mut game = create_game(2);
    game.use_custom_board(vec![vec![true, true], vec![true, true]]).unwrap();
    game.update_game();

    assert_eq!(game.board, vec![vec![true, true], vec![true, true]]);
}

#[test]
fn three_distinct_neighbors_create_a_cell() {
    let mut game = create_game(2);
    game.use_custom_board(vec![vec![false, true], vec![true, true]]).unwrap();
    game.update_game();

    assert_eq!(game.board, vec![vec![true, true], vec![true, true]]);
}

#[test]
fn one_cell_is_not_its_own_neighbor() {
    let mut game = create_game(1);
    game.insert_cell(0, 0).unwrap();
    game.update_game();

    assert_eq!(game.board, vec![vec![false]]);
}
