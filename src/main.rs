use std::io;

const PLAYER_X: char = 'X';
const PLAYER_O: char = 'O';
const BOARD_SIZE: usize = 3;

type Board = [[char; BOARD_SIZE]; BOARD_SIZE];

fn intilize_board() -> Board {
    return [['□'; BOARD_SIZE]; BOARD_SIZE];
}

fn print_board(board: &Board) {
    for row in board {
        for col in row {
            print!(" {}", col);
        }
        println!(" ");
    }
}

fn check_wining_condition(current_player: char, board: &Board) -> bool {
    // check row matches
    for row in 0..BOARD_SIZE {
        if board[row][0] == current_player
            && board[row][1] == current_player
            && board[row][2] == current_player
        {
            return true;
        }
    }

    // check col match
    for col in 0..BOARD_SIZE {
        if board[0][col] == current_player
            && board[1][col] == current_player
            && board[2][col] == current_player
        {
            return true;
        }
    }

    // check digonals
    if (board[0][0] == current_player
        && board[1][1] == current_player
        && board[2][2] == current_player)
        || (board[2][0] == current_player
            && board[1][1] == current_player
            && board[0][2] == current_player)
    {
        return true;
    }

    return false;
}

fn check_draw(board: &Board) -> bool {
    for row in board {
        for col in row {
            if *col == '□' {
                return false;
            }
        }
    }
    return true;
}

fn get_move(current_player: char, board: &Board) -> (usize, usize) {
    loop {
        let mut input = String::new();

        println!("player {} enter cordinates (row, col)", current_player);
        io::stdin()
            .read_line(&mut input)
            .expect("unabel to get input");

        let coordinates: Vec<usize> = input
            .split_whitespace()
            .flat_map(str::parse::<usize>)
            .collect();

        if coordinates.len() == 2 {
            let (row, col) = (coordinates[0], coordinates[1]);

            if row < BOARD_SIZE && col < BOARD_SIZE && board[row][col] == '□' {
                return (row, col);
            }
            println!("invalid input");
            continue;
        }
    }
}

fn play_game() {
    let mut board: Board = intilize_board();
    let mut current_player: char = PLAYER_X;

    loop {
        println!("current baord ");
        print_board(&board);

        let (row, col) = get_move(current_player, &board);
        board[row][col] = current_player;

        if check_wining_condition(current_player, &board) {
            println!("player {} win the game ", current_player);
            print_board(&board);
            break;
        }

        if check_draw(&board) {
            println!("Match is draw");
            print_board(&board);
            break;
        }

        if current_player == PLAYER_X {
            current_player = PLAYER_O;
        } else {
            current_player = PLAYER_X;
        }
    }
}

fn main() {
    println!("welcome to tik tac toe");
    play_game();
}
