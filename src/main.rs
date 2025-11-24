mod constants;
mod worm;
mod world;
mod state;
mod ui;

use macroquad::prelude::*;
use state::{GameState, Scene};
use constants::SCREEN_SIZE;

// 게임이 실행될 때 창의 크기, 제목, 크기 조절 가능 여부를 설정하는 헬퍼 함수
fn window_conf() -> Conf {
    Conf {
        window_title: "Worm Game".to_owned(),
        window_width: SCREEN_SIZE as i32,
        window_height: SCREEN_SIZE as i32,
        window_resizable: false, // 사용자가 마우스로 창 크기를 조절하지 못하게 막음 (맵 깨짐 방지)
        ..Default::default()
    }
}

// 키보드 화살표 키를 입력받아 지렁이의 다음 방향을 설정하는 헬퍼 함수
fn handle_player_input(world: &mut world::GameWorld) {
    if let Some(player) = world.worms.iter_mut().find(|w| w.is_player && w.alive) {
        let current_dir = player.direction;
        
        // 각 방향키 입력 확인 (현재 진행 방향의 반대 방향으로는 갈 수 없음)
        if is_key_pressed(KeyCode::Up) && current_dir != IVec2::new(0, 1) {
            player.next_dir = IVec2::new(0, -1);
        }
        if is_key_pressed(KeyCode::Down) && current_dir != IVec2::new(0, -1) {
            player.next_dir = IVec2::new(0, 1);
        }
        if is_key_pressed(KeyCode::Left) && current_dir != IVec2::new(1, 0) {
            player.next_dir = IVec2::new(-1, 0);
        }
        if is_key_pressed(KeyCode::Right) && current_dir != IVec2::new(-1, 0) {
            player.next_dir = IVec2::new(1, 0);
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game_state = GameState::new();
    loop {
        let mut next_scene: Option<Scene> = None;
        match &mut game_state.current_scene {

            // 시작 화면
            Scene::StartMenu => {
                if let Some(scene) = ui::draw_start_menu(&mut game_state.ai_count_setting) {
                    next_scene = Some(scene);
                }
            }

            // 게임 화면
            Scene::Playing(world) => {
                handle_player_input(world); // 플레이어의 키보드 입력
                world.update(); // 게임 로직 업데이트
                ui::draw_game(world); // 변경된 상태를 화면에 그리기
                if let Some(is_win) = world.check_result() { // 승패 확인
                    let score = world.worms.iter()
                        .find(|w| w.is_player)
                        .map(|w| w.body.len())
                        .unwrap_or(0);
                    
                    next_scene = Some(Scene::GameOver(is_win, score));
                }
            }
            
            // 종료 화면
            Scene::GameOver(is_win, score) => {
                if let Some(scene) = ui::draw_game_over(*is_win, *score) {
                    next_scene = Some(scene);
                }
            }
        }

        if let Some(scene) = next_scene {
            game_state.current_scene = scene;
        }

        next_frame().await
    }
}