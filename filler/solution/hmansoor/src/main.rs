use std::collections::VecDeque;
use std::io::{self, BufRead, Write};

// ===================================================================================
// DATA STRUCTURES & HELPERS
// ===================================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point { y: i32, x: i32 }

struct Board {
    height: i32,
    width: i32,
    grid: Vec<Vec<char>>,
}

struct Piece {
    height: i32,
    width: i32,
    points: Vec<Point>,
}

/// A clean representation of the game state, using a player ID.
struct GameState {
    board: Board,
    piece: Piece,
    player_id: u8,
}

/// Returns the characters for the current player (base, recent).
fn get_my_chars(player_id: u8) -> (char, char) {
    if player_id == 1 { ('@', 'a') } else { ('$', 's') }
}

/// Returns the characters for the opponent player (base, recent).
fn get_opp_chars(player_id: u8) -> (char, char) {
    if player_id == 1 { ('$', 's') } else { ('@', 'a') }
}

// ===================================================================================
// PARSING LOGIC
// ===================================================================================

fn parse_player_id<R: BufRead>(reader: &mut R) -> u8 {
    let mut line = String::new();
    reader.read_line(&mut line).expect("Failed to read player info line.");
    if line.contains("exec p1") { 1 } else { 2 }
}

fn parse_board<R: BufRead>(reader: &mut R) -> Board {
    let mut line = String::new();
    loop {
        line.clear();
        reader.read_line(&mut line).expect("Failed to read board line.");
        if line.starts_with("Anfield") || line.is_empty() {
            break;
        }
    }
    if line.is_empty() { return Board { height: 0, width: 0, grid: vec![] }; }

    let parts: Vec<&str> = line.split_whitespace().collect();
    let height: i32 = parts[1].parse().expect("Failed to parse board height.");
    let width: i32 = parts[2].trim_end_matches(':').parse().expect("Failed to parse board width.");

    reader.read_line(&mut String::new()).expect("Failed to skip board header.");

    let mut grid = Vec::with_capacity(height as usize);
    for _ in 0..height {
        line.clear();
        reader.read_line(&mut line).expect("Failed to read grid row.");
        let grid_row: Vec<char> = line.split_whitespace().last().unwrap_or("").chars().collect();
        if grid_row.len() as i32 == width {
            grid.push(grid_row);
        }
    }
    Board { height, width, grid }
}

fn parse_piece<R: BufRead>(reader: &mut R) -> Piece {
    let mut line = String::new();
    loop {
        line.clear();
        reader.read_line(&mut line).expect("Failed to read piece line.");
        if line.starts_with("Piece") || line.is_empty() {
            break;
        }
    }
    if line.is_empty() { return Piece { height: 0, width: 0, points: vec![] }; }

    let parts: Vec<&str> = line.split_whitespace().collect();
    let height: i32 = parts[1].parse().expect("Failed to parse piece height.");
    let width: i32 = parts[2].trim_end_matches(':').parse().expect("Failed to parse piece width.");

    let mut points = Vec::new();
    for y in 0..height {
        line.clear();
        reader.read_line(&mut line).expect("Failed to read piece row.");
        for (x, ch) in line.trim().chars().enumerate() {
            if ch == '*' || ch == '#' {
                points.push(Point { y, x: x as i32 });
            }
        }
    }
    Piece { height, width, points }
}

// ===================================================================================
// STRATEGY & PLACEMENT LOGIC
// ===================================================================================

fn is_valid_placement(state: &GameState, pos: Point) -> bool {
    let (my_c1, my_c2) = get_my_chars(state.player_id);
    let (opp_c1, opp_c2) = get_opp_chars(state.player_id);
    let mut overlap_count = 0;

    for p in &state.piece.points {
        let board_y = pos.y + p.y;
        let board_x = pos.x + p.x;

        if !(board_y >= 0 && board_y < state.board.height && board_x >= 0 && board_x < state.board.width) {
            return false;
        }

        let cell = state.board.grid[board_y as usize][board_x as usize];
        if cell == opp_c1 || cell == opp_c2 { return false; }
        if cell == my_c1 || cell == my_c2 { overlap_count += 1; }
    }
    overlap_count == 1
}

fn generate_heatmap(board: &Board, player_id: u8) -> Vec<Vec<i32>> {
    let mut heatmap = vec![vec![i32::MAX; board.width as usize]; board.height as usize];
    let mut queue = VecDeque::new();
    let (opp_c1, opp_c2) = get_opp_chars(player_id);

    for y in 0..board.height {
        for x in 0..board.width {
            let cell = board.grid[y as usize][x as usize];
            if cell == opp_c1 || cell == opp_c2 {
                heatmap[y as usize][x as usize] = 0;
                queue.push_back((Point { y, x }, 0));
            }
        }
    }

    while let Some((pos, dist)) = queue.pop_front() {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dy == 0 && dx == 0 { continue; }
                let next_pos = Point { y: pos.y + dy, x: pos.x + dx };
                if next_pos.y >= 0 && next_pos.y < board.height && next_pos.x >= 0 && next_pos.x < board.width {
                    let (ny, nx) = (next_pos.y as usize, next_pos.x as usize);
                    if heatmap[ny][nx] > dist + 1 {
                        heatmap[ny][nx] = dist + 1;
                        queue.push_back((next_pos, dist + 1));
                    }
                }
            }
        }
    }
    heatmap
}

fn find_best_move(state: &GameState) -> Point {
    let heatmap = generate_heatmap(&state.board, state.player_id);
    let mut best_move = Point { y: 0, x: 0 };
    let mut min_score = i32::MAX;

    for y in -state.piece.height..state.board.height {
        for x in -state.piece.width..state.board.width {
            let current_pos = Point { y, x };
            if is_valid_placement(state, current_pos) {
                let mut score = 0;
                for p in &state.piece.points {
                    let board_y = (current_pos.y + p.y) as usize;
                    let board_x = (current_pos.x + p.x) as usize;
                    score += heatmap[board_y][board_x];
                }
                if score < min_score {
                    min_score = score;
                    best_move = current_pos;
                }
            }
        }
    }
    best_move
}

// ===================================================================================
// MAIN GAME LOOP
// ===================================================================================

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let player_id = parse_player_id(&mut reader);

    loop {
        let board = parse_board(&mut reader);
        if board.height == 0 { break; }
        let piece = parse_piece(&mut reader);
        if piece.points.is_empty() { continue; }

        let game_state = GameState { board, piece, player_id };
        let best_move = find_best_move(&game_state);

        println!("{} {}", best_move.y, best_move.x);
        io::stdout().flush().unwrap();
    }
}

// ===================================================================================
// UNIT TESTS
// ===================================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_game_state(grid: Vec<Vec<char>>, piece_points: Vec<Point>, player_id: u8) -> GameState {
        let board = Board {
            height: grid.len() as i32,
            width: if grid.is_empty() { 0 } else { grid[0].len() as i32 },
            grid,
        };
        let piece = Piece {
            height: piece_points.iter().map(|p| p.y).max().unwrap_or(0) + 1,
            width: piece_points.iter().map(|p| p.x).max().unwrap_or(0) + 1,
            points: piece_points,
        };
        GameState { board, piece, player_id }
    }

    #[test]
    fn test_valid_placement_simple() {
        let grid = vec![vec!['.', '.', '.'], vec!['.', '@', '.'], vec!['.', '.', '.']];
        let piece = vec![Point { y: 0, x: 0 }];
        let state = create_test_game_state(grid, piece, 1);
        let placement = Point { y: 1, x: 1 };
        assert!(is_valid_placement(&state, placement));
    }

    #[test]
    fn test_invalid_placement_no_overlap() {
        let grid = vec![vec!['.', '.', '.'], vec!['.', '@', '.']];
        let piece = vec![Point { y: 0, x: 0 }];
        let state = create_test_game_state(grid, piece, 1);
        let placement = Point { y: 0, x: 0 };
        assert!(!is_valid_placement(&state, placement));
    }

    #[test]
    fn test_invalid_placement_two_overlaps() {
        let grid = vec![vec!['@', '@']];
        let piece = vec![Point { y: 0, x: 0 }, Point { y: 0, x: 1 }];
        let state = create_test_game_state(grid, piece, 1);
        let placement = Point { y: 0, x: 0 };
        assert!(!is_valid_placement(&state, placement));
    }

    #[test]
    fn test_invalid_placement_opponent_overlap() {
        let grid = vec![vec!['.', '@', '$'], vec!['.', '.', '.']];
        let piece = vec![Point { y: 0, x: 0 }, Point { y: 0, x: 1 }];
        let state = create_test_game_state(grid, piece, 1);
        let placement = Point { y: 0, x: 1 };
        assert!(!is_valid_placement(&state, placement));
    }

    #[test]
    fn test_invalid_placement_out_of_bounds() {
        let grid = vec![vec!['.']];
        let piece = vec![Point { y: 0, x: 0 }];
        let state = create_test_game_state(grid, piece, 1);
        let placement = Point { y: 1, x: 1 };
        assert!(!is_valid_placement(&state, placement));
    }

    #[test]
    fn test_valid_placement_with_player_2() {
        let grid = vec![vec!['.', '$', '.'], vec!['.', '.', '@']];
        let piece = vec![Point { y: 0, x: 0 }];
        let state = create_test_game_state(grid, piece, 2);
        let placement = Point { y: 0, x: 1 };
        assert!(is_valid_placement(&state, placement));
    }

    #[test]
    fn test_valid_placement_handles_lowercase() {
        let grid = vec![vec!['.', 'a', '.']];
        let piece = vec![Point { y: 0, x: 0 }];
        let state = create_test_game_state(grid, piece, 1);
        let placement = Point { y: 0, x: 1 };
        assert!(is_valid_placement(&state, placement));
    }

    #[test]
    fn test_invalid_placement_on_opponent_lowercase() {
        let grid = vec![vec!['@', 's']];
        let piece = vec![Point { y: 0, x: 0 }, Point { y: 0, x: 1 }];
        let state = create_test_game_state(grid, piece, 1);
        let placement = Point { y: 0, x: 0 };
        assert!(!is_valid_placement(&state, placement));
    }
}
