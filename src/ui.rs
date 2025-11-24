use crate::constants::*;
use crate::state::Scene;
use crate::world::GameWorld;
use macroquad::prelude::*;

// 화면 중앙에 텍스트 그리는 헬퍼함수
fn draw_centered_text(text: &str, y: f32, font_size: f32, color: Color) {
    let dims = measure_text(text, None, font_size as u16, 1.0);
    draw_text(
        text,
        screen_width() / 2.0 - dims.width / 2.0,
        y,
        font_size,
        color,
    );
}

// 화면 정중앙에 버튼 그리는 헬퍼함수
fn draw_centered_button(text: &str, y: f32, width: f32, height: f32) -> bool {
    let x = screen_width() / 2.0 - width / 2.0;
    draw_custom_button(text, x, y, width, height)
}

// 지정된 위치에 버튼 그리는 헬퍼함수
fn draw_custom_button(text: &str, x: f32, y: f32, width: f32, height: f32) -> bool {
    let mouse_pos = mouse_position();
    let rect = Rect::new(x, y, width, height);
    
    // 마우스 오버 확인
    let is_hover = rect.contains(vec2(mouse_pos.0, mouse_pos.1));
    let color = if is_hover { DARKGRAY } else { LIGHTGRAY }; 
    
    draw_rectangle(x, y, width, height, color);
    
    // 텍스트 중앙 정렬
    let text_dims = measure_text(text, None, 30, 1.0);
    draw_text(
        text,
        x + (width - text_dims.width) / 2.0,
        y + (height - text_dims.height) / 2.0 + text_dims.offset_y,
        30.0,
        BLACK,
    );

    // 클릭 확인
    is_hover && is_mouse_button_pressed(MouseButton::Left)
}

// 시작 화면 그리기 (화면 전환이 필요하면 Some(Scene) 반환)
pub fn draw_start_menu(ai_count: &mut usize) -> Option<Scene> {
    clear_background(BACKGROUND_COLOR);

    // 제목
    draw_centered_text(TITLE_TEXT, 150.0, 60.0, TEXT_COLOR);

    // AI 설정 GUI
    let base_y = 300.0;
    draw_centered_text(AI_COUNT_LABEL, base_y, 30.0, TEXT_COLOR);

    // 현재 숫자 표시
    let count_str = format!("{}", ai_count);
    draw_centered_text(&count_str, base_y + 75.0, 50.0, PLAYER_COLOR);

    // 버튼 배치 계산
    let center_x = screen_width() / 2.0;
    let btn_size = 50.0;
    let spacing = 70.0;

    // [-] 버튼 (중앙에서 왼쪽으로 spacing만큼 이동)
    if draw_custom_button(BTN_MINUS, center_x - spacing - btn_size, base_y + 40.0, btn_size, btn_size) {
        if *ai_count > 1 {
            *ai_count -= 1;
        }
    }
    
    // [+] 버튼 (중앙에서 오른쪽으로 spacing만큼 이동)
    if draw_custom_button(BTN_PLUS, center_x + spacing, base_y + 40.0, btn_size, btn_size) {
        if *ai_count < MAX_AI_COUNT {
            *ai_count += 1;
        }
    }

    // 시작 버튼
    if draw_centered_button(BTN_START, 500.0, 250.0, 60.0) {
        let world = GameWorld::new(*ai_count);
        return Some(Scene::Playing(world));
    }

    None
}

// 게임 화면 그리기
pub fn draw_game(world: &GameWorld) {
    clear_background(BACKGROUND_COLOR);

    let map_size = world.map_size;
    let board_px = map_size as f32 * CELL_SIZE;
    let line_thickness = 1.0;

    // 세로선 그리기
    for x in 1..map_size {
        let x_pos = x as f32 * CELL_SIZE;
        draw_line(x_pos, 0.0, x_pos, board_px, line_thickness, GRID_LINE_COLOR);
    }

    // 가로선 그리기
    for y in 1..map_size {
        let y_pos = y as f32 * CELL_SIZE;
        draw_line(0.0, y_pos, board_px, y_pos, line_thickness, GRID_LINE_COLOR);
    }

    // 맵 테두리 그리기
    draw_rectangle_lines(0.0, 0.0, board_px, board_px, 5.0, WALL_COLOR);

    // 먹이 그리기
    for food in &world.foods {
        draw_rectangle(
            food.x as f32 * CELL_SIZE,
            food.y as f32 * CELL_SIZE,
            CELL_SIZE,
            CELL_SIZE,
            FOOD_COLOR,
        );
    }

    // 지렁이 그리기
    for worm in &world.worms {
        if !worm.alive { continue; }
        
        for part in &worm.body {
            draw_rectangle(
                part.x as f32 * CELL_SIZE,
                part.y as f32 * CELL_SIZE,
                CELL_SIZE,
                CELL_SIZE,
                worm.color,
            );
        }
        
        // 머리 표시 (반투명 하이라이트)
        let head = worm.head();
        draw_rectangle(
             head.x as f32 * CELL_SIZE + 5.0,
             head.y as f32 * CELL_SIZE + 5.0,
             CELL_SIZE - 10.0,
             CELL_SIZE - 10.0,
             Color::new(1.0, 1.0, 1.0, 0.5), 
        );
    }
}

// 종료 화면 그리기
pub fn draw_game_over(is_win: bool, score: usize) -> Option<Scene> {
    clear_background(BACKGROUND_COLOR);

    // 결과 메시지
    let (msg, color) = if is_win {
        (MSG_VICTORY, WIN_COLOR)
    } else {
        (MSG_DEFEAT, LOSE_COLOR)
    };
    draw_centered_text(msg, 150.0, 80.0, color);
    
    // 플레이어 지렁이의 최종 길이
    let score_text = format!("{}{}", SCORE_PREFIX, score);
    draw_centered_text(&score_text, 250.0, 40.0, TEXT_COLOR);

    // 다시하기 버튼
    if draw_centered_button(BTN_RETRY, 400.0, 250.0, 60.0) {
        return Some(Scene::StartMenu);
    }

    // 종료 버튼
    if draw_centered_button(BTN_QUIT, 500.0, 250.0, 60.0) {
        std::process::exit(0);
    }

    None
}