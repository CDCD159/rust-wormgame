use macroquad::color::{Color, GREEN, RED, YELLOW, WHITE, BLACK, LIGHTGRAY};

// 맵 및 화면 설정
pub const GRID_SIZE: i32 = 32; // N: 격자 크기
pub const CELL_SIZE: f32 = 20.0; // 화면에 그릴 격자 한 칸의 크기
pub const SCREEN_SIZE: f32 = GRID_SIZE as f32 * CELL_SIZE; // 전체 화면 크기

// 게임 플레이 설정
pub const INIT_WORM_LENGTH: usize = 4; // L: 초기 지렁이 길이
pub const SPAWN_SLOTS_PER_SIDE: i32 = 4; // M: 한쪽 변의 스폰 슬롯 개수
pub const MAX_AI_COUNT: usize = (SPAWN_SLOTS_PER_SIDE * 2 - 1) as usize; // 최대 AI 수 (2M - 1)
pub const FOOD_SPAWN_INTERVAL: f64 = 3.0; // K: 먹이 생성 주기 (초)
pub const MOVE_INTERVAL: f64 = 0.3; // 지렁이가 한 칸을 이동하는데 걸리는 시간 (초)

// 색상 설정
pub const PLAYER_COLOR: Color = GREEN;
pub const AI_COLOR: Color = RED;
pub const FOOD_COLOR: Color = YELLOW;
pub const GRID_LINE_COLOR: Color = LIGHTGRAY;
pub const WALL_COLOR: Color = BLACK;
pub const BACKGROUND_COLOR: Color = WHITE;
pub const TEXT_COLOR: Color = BLACK;
pub const WIN_COLOR: Color = GREEN;
pub const LOSE_COLOR: Color = RED;

// 시작 화면
pub const TITLE_TEXT: &str = "WORM GAME";
pub const AI_COUNT_LABEL: &str = "AI WORMS COUNT";
pub const BTN_MINUS: &str = "-";
pub const BTN_PLUS: &str = "+";
pub const BTN_START: &str = "GAME START";

// 종료 화면
pub const MSG_VICTORY: &str = "VICTORY!";
pub const MSG_DEFEAT: &str = "DEFEAT!";
pub const SCORE_PREFIX: &str = "FINAL LENGTH: ";
pub const BTN_RETRY: &str = "PLAY AGAIN";
pub const BTN_QUIT: &str = "QUIT";