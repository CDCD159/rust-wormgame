use crate::world::GameWorld;

pub enum Scene {
    StartMenu,
    Playing(GameWorld),
    GameOver(bool, usize),
}

pub struct GameState {
    pub current_scene: Scene,
    pub ai_count_setting: usize,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            current_scene: Scene::StartMenu,
            ai_count_setting: 1,
        }
    }
}