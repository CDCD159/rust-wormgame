use macroquad::prelude::{Color, IVec2};
use std::collections::VecDeque;

#[derive(Clone, PartialEq)]
pub struct Worm {
    pub body: VecDeque<IVec2>, // 몸통 좌표 리스트 (맨 앞쪽이 꼬리, 맨 뒷쪽이 머리)
    pub direction: IVec2, // 현재 이동 방향 (ex: (0, 1) = 아래)
    pub next_dir: IVec2, // 다음 이동 방향 (입력 버퍼)
    pub color: Color,
    pub is_player: bool,
    pub alive: bool,
}

impl Worm {
    pub fn new(start_pos: IVec2, start_dir: IVec2, length: usize, color: Color, is_player: bool) -> Self {
        let mut body = VecDeque::new();
        
        // 초기 길이만큼 몸통 생성 (진행 반대 방향으로 몸통을 늘림)
        // ex: 머리가 (5,5)이고 오른쪽(1,0)을 보면, 몸통은 (4,5), (3,5)... 순으로 생성
        for i in 0..length {
            let part = start_pos - (start_dir * i as i32);
            body.push_front(part);
        }

        Self {
            body,
            direction: start_dir,
            next_dir: start_dir,
            color,
            is_player,
            alive: true,
        }
    }

    // 머리 위치 반환
    pub fn head(&self) -> IVec2 {
        *self.body.back().unwrap()
    }

    // 이동 함수: 머리를 늘리고 꼬리를 잘라서 이동
    // grow: true면 꼬리를 자르지 않음 (먹이 먹었을 때)
    pub fn move_forward(&mut self, grow: bool) {
        if !self.alive { return; }

        self.direction = self.next_dir;
        let new_head = self.head() + self.direction;

        self.body.push_back(new_head);
        if !grow {
            self.body.pop_front();
        }
    }
}