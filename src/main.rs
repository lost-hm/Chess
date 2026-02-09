use macroquad::{miniquad::conf::Icon, prelude::*};

const ICON_16: [u8; 1024] = *include_bytes!("icon16.rgba");
const ICON_32: [u8; 4096] = *include_bytes!("icon32.rgba");
const ICON_64: [u8; 16384] = *include_bytes!("icon64.rgba");

fn window_conf() -> Conf {
    Conf {
        window_title: "Chess".to_owned(),
        fullscreen: false,
        window_resizable: true,

        /* Sets window_width and window_height very high so the program launches fullscreen,
         *   with the taskbar and title bar visible depending on Macroquad's behavior. */
        window_width: 4000,
        window_height: 4000,

        icon: Some(Icon {
            small: ICON_16,
            medium: ICON_32,
            big: ICON_64,
        }),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let board: Texture2D = load_texture("asset/board.png").await.unwrap();

    let black_bishop: Texture2D = load_texture("asset/pieces-basic-png/black-bishop.png")
        .await
        .unwrap();
    let black_king: Texture2D = load_texture("asset/pieces-basic-png/black-king.png")
        .await
        .unwrap();
    let black_knight: Texture2D = load_texture("asset/pieces-basic-png/black-knight.png")
        .await
        .unwrap();
    let black_pawn: Texture2D = load_texture("asset/pieces-basic-png/black-pawn.png")
        .await
        .unwrap();
    let black_queen: Texture2D = load_texture("asset/pieces-basic-png/black-queen.png")
        .await
        .unwrap();
    let black_rook: Texture2D = load_texture("asset/pieces-basic-png/black-rook.png")
        .await
        .unwrap();
    let white_bishop: Texture2D = load_texture("asset/pieces-basic-png/white-bishop.png")
        .await
        .unwrap();
    let white_king: Texture2D = load_texture("asset/pieces-basic-png/white-king.png")
        .await
        .unwrap();
    let white_knight: Texture2D = load_texture("asset/pieces-basic-png/white-knight.png")
        .await
        .unwrap();
    let white_pawn: Texture2D = load_texture("asset/pieces-basic-png/white-pawn.png")
        .await
        .unwrap();
    let white_queen: Texture2D = load_texture("asset/pieces-basic-png/white-queen.png")
        .await
        .unwrap();
    let white_rook: Texture2D = load_texture("asset/pieces-basic-png/white-rook.png")
        .await
        .unwrap();

    /* Initializes the screen to ensure screen_width() and screen_height() return valid values for subsequent calculations. */
    next_frame().await;

    let board_position = (
        (screen_width() - board.size().x) / 2.,
        (screen_height() - board.size().y) / 2.,
    );
    let position_string = "r1bk3r/p2pBpNp/n4n2/1p1NP2P/6P1/3P4/P1P1K3/q5b1";

    loop {
        clear_background(GOLD);

        draw_texture(&board, board_position.0, board_position.1, WHITE);

        /* Start from the first square of the board, needs to be reset every frame */
        let mut piece_position = board_position;

        for i in 0..position_string.len() {
            let current = position_string.chars().nth(i).unwrap();
            if current.is_ascii_alphabetic() {
                match current {
                    'r' => draw_texture(&black_rook, piece_position.0, piece_position.1, WHITE),
                    'n' => draw_texture(&black_knight, piece_position.0, piece_position.1, WHITE),
                    'b' => draw_texture(&black_bishop, piece_position.0, piece_position.1, WHITE),
                    'q' => draw_texture(&black_queen, piece_position.0, piece_position.1, WHITE),
                    'k' => draw_texture(&black_king, piece_position.0, piece_position.1, WHITE),
                    'p' => draw_texture(&black_pawn, piece_position.0, piece_position.1, WHITE),
                    'R' => draw_texture(&white_rook, piece_position.0, piece_position.1, WHITE),
                    'N' => draw_texture(&white_knight, piece_position.0, piece_position.1, WHITE),
                    'B' => draw_texture(&white_bishop, piece_position.0, piece_position.1, WHITE),
                    'Q' => draw_texture(&white_queen, piece_position.0, piece_position.1, WHITE),
                    'K' => draw_texture(&white_king, piece_position.0, piece_position.1, WHITE),
                    'P' => draw_texture(&white_pawn, piece_position.0, piece_position.1, WHITE),
                    _ => {}
                }
                piece_position.0 += 64.;
            } else if current.is_ascii_digit() {
                piece_position.0 += 64. * current.to_digit(10).unwrap() as f32;
            } else if current == '/' {
                piece_position.1 += 64.;
                piece_position.0 = board_position.0;
            }
        }

        next_frame().await;
    }
}
