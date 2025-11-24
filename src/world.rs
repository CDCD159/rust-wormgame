use crate::constants::*;
use crate::worm::Worm;
use macroquad::prelude::*;
use ::rand::seq::SliceRandom; 
use ::rand::Rng; 

// 게임 세계 전체를 관리하는 구조체
pub struct GameWorld {
    pub worms: Vec<Worm>,
    pub foods: Vec<IVec2>,
    pub food_timer: f64, // 먹이 생성용 타이머
    pub move_timer: f64, // 이동 속도 조절용 타이머
    pub map_size: i32,
}

impl GameWorld {
    pub fn new(ai_count: usize) -> Self {
        let mut rng = ::rand::thread_rng();
        let mut worms = Vec::new();
        let mut spawn_slots = Vec::new();

        // 좌측 스폰 포인트 생성 (오른쪽을 바라봄)
        for i in 0..SPAWN_SLOTS_PER_SIDE {
            let y = (GRID_SIZE / (SPAWN_SLOTS_PER_SIDE + 1)) * (i + 1);
            spawn_slots.push((IVec2::new(1, y), IVec2::new(1, 0))); 
        }

        // 우측 스폰 포인트 생성 (왼쪽을 바라봄)
        for i in 0..SPAWN_SLOTS_PER_SIDE {
            let y = (GRID_SIZE / (SPAWN_SLOTS_PER_SIDE + 1)) * (i + 1);
            spawn_slots.push((IVec2::new(GRID_SIZE - 2, y), IVec2::new(-1, 0))); 
        }

        // 자리를 랜덤하게 섞음
        spawn_slots.shuffle(&mut rng);

        // 플레이어 생성 (첫 번째 자리)
        if let Some((pos, dir)) = spawn_slots.pop() {
            worms.push(Worm::new(pos, dir, INIT_WORM_LENGTH, PLAYER_COLOR, true));
        }

        // 5. AI 생성 (설정된 마릿수만큼)
        let actual_ai_count = ai_count.min(spawn_slots.len());
        for _ in 0..actual_ai_count {
            if let Some((pos, dir)) = spawn_slots.pop() {
                worms.push(Worm::new(pos, dir, INIT_WORM_LENGTH, AI_COLOR, false));
            }
        }

        Self {
            worms,
            foods: Vec::new(),
            food_timer: 0.0,
            move_timer: 0.0,
            map_size: GRID_SIZE,
        }
    }

    // 매 프레임 마다 호출되는 업데이트 함수
    pub fn update(&mut self) {
        let dt = get_frame_time() as f64;
        
        // K초마다 먹이 생성
        self.food_timer += dt;
        if self.food_timer >= FOOD_SPAWN_INTERVAL {
            self.food_timer = 0.0;
            self.spawn_food();
        }

        // MOVE_INTERVAL 초마다 이동
        self.move_timer += dt;
        if self.move_timer >= MOVE_INTERVAL {
            self.move_timer = 0.0;
            self.update_movement();
        }
    }

    // 지렁이 이동 및 상호작용 처리 함수
    fn update_movement(&mut self) {
        for i in 0..self.worms.len() {
            if !self.worms[i].alive { continue; }

            // AI라면 다음 움직임 계산
            if !self.worms[i].is_player {
                let next_move = self.calculate_ai_move(i);
                self.worms[i].next_dir = next_move;
            }

            // 벽 미끄러지기 처리
            self.handle_wall_sliding(i);

            // 최종 이동할 머리 위치 미리 계산
            let next_head = self.worms[i].head() + self.worms[i].next_dir; 
            
            // 먹이 섭취 여부 확인
            let mut ate_food = false;
            if let Some(idx) = self.foods.iter().position(|&f| f == next_head) {
                self.foods.remove(idx);
                ate_food = true;
            }

            // 지렁이 전진
            self.worms[i].move_forward(ate_food);
        }
        
        // 이동 후 충돌 판정
        self.check_collisions();
    }

    // 충돌 판정 판별 함수
    fn check_collisions(&mut self) {
        let mut deaths = Vec::new();

        for i in 0..self.worms.len() {
            if !self.worms[i].alive { continue; }

            let head = self.worms[i].head();

            // 누군가의 몸통과 부딪혔는지 확인
            let mut collided = false;
            for (j, other) in self.worms.iter().enumerate() {
                if !other.alive { continue; }
                
                let body_len = other.body.len();
                if body_len < 2 { continue; }

                // 머리를 제외한 몸통 검사
                for k in 0..body_len - 1 {
                    if other.body[k] == head {
                        collided = true;
                        break;
                    }
                }
                
                if collided { break; }
                
                // 정면 충돌 (머리 vs 머리)
                if i != j && other.head() == head {
                    deaths.push(j); // 상대방도 죽고
                    collided = true; // 나도 죽음
                }
            }

            if collided {
                deaths.push(i);
            }
        }

        // 중복 제거 후 실제 사망 처리
        deaths.sort_unstable();
        deaths.dedup();

        for &idx in &deaths {
            let worm = &mut self.worms[idx];
            if worm.alive {
                worm.alive = false;
                // 죽은 지렁이의 몸통은 모두 먹이로 변환
                for part in &worm.body {
                    self.foods.push(*part);
                }
            }
        }
    }

    // 맵 안쪽인지 확인하는 헬퍼 함수
    fn is_safe_boundary(&self, pos: IVec2) -> bool {
        pos.x >= 0 && pos.x < self.map_size && pos.y >= 0 && pos.y < self.map_size
    }

    // 벽 미끄러지기 로직 (죽지 않고 옆으로 꺾기)
    fn handle_wall_sliding(&mut self, idx: usize) {
        let current_next_dir = self.worms[idx].next_dir;
        let next_pos = self.worms[idx].head() + current_next_dir;

        // 갈 곳이 벽이면 갈 수 있는 곳으로 방향 전환
        if !self.is_safe_boundary(next_pos) {
            let left_turn = IVec2::new(current_next_dir.y, -current_next_dir.x);
            let right_turn = IVec2::new(-current_next_dir.y, current_next_dir.x);
            
            let pos_left = self.worms[idx].head() + left_turn;
            let pos_right = self.worms[idx].head() + right_turn;

            let left_valid = self.is_safe_boundary(pos_left);
            let right_valid = self.is_safe_boundary(pos_right);

            if left_valid && right_valid {
                 if ::rand::thread_rng().gen_bool(0.5) {
                     self.worms[idx].next_dir = left_turn;
                 } else {
                     self.worms[idx].next_dir = right_turn;
                 }
            } else if left_valid {
                self.worms[idx].next_dir = left_turn;
            } else if right_valid {
                self.worms[idx].next_dir = right_turn;
            }
        }
    }

    // AI 이동 알고리즘 (Heuristic + Random)
    fn calculate_ai_move(&self, idx: usize) -> IVec2 {
        let worm = &self.worms[idx];
        let head = worm.head();
        let possible_dirs = [
            IVec2::new(0, -1), // 상
            IVec2::new(0, 1),  // 하
            IVec2::new(-1, 0), // 좌
            IVec2::new(1, 0),  // 우
        ];

        let mut best_dir = worm.direction;
        let mut max_score = -99999;

        for &dir in &possible_dirs {
            // 바로 뒤로 도는 건 불가능하므로 제외
            if dir == -worm.direction { continue; }

            let next_pos = head + dir;
            let mut score = 0;

            // 생존 점수 계산
            for other in &self.worms {
                if !other.alive { continue; }
                if other.body.contains(&next_pos) {
                    score -= 100; 
                    break;
                }
            }

            // 먹이 점수 계산
            if !self.foods.is_empty() {
                let mut min_dist = i32::MAX;
                for &food in &self.foods {
                    let dist = (food.x - next_pos.x).abs() + (food.y - next_pos.y).abs();
                    if dist < min_dist {
                        min_dist = dist;
                    }
                }
                score += (self.map_size * 2 - min_dist) * 2;
            }

            // 랜덤 노이즈 추가
            let noise: i32 = ::rand::thread_rng().gen_range(-10..10);
            score += noise;

            // 최고 점수 방향 선택
            if score > max_score {
                max_score = score;
                best_dir = dir;
            }
        }
        best_dir
    }

    // 랜덤 위치에 먹이 생성
    fn spawn_food(&mut self) {
        let mut rng = ::rand::thread_rng();
        let mut attempt = 0;
        
        // 빈 공간을 찾기 위해 최대 20번 시도
        while attempt < 20 {
            let x = rng.gen_range(0..self.map_size);
            let y = rng.gen_range(0..self.map_size);
            let pos = IVec2::new(x, y);

            let mut on_worm = false;
            // 지렁이 몸통 위에는 생성 안 함
            for w in &self.worms {
                if w.alive && w.body.contains(&pos) {
                    on_worm = true;
                    break;
                }
            }
            // 이미 있는 먹이 위치도 피함
            if !on_worm && !self.foods.contains(&pos) {
                self.foods.push(pos);
                break;
            }
            attempt += 1;
        }
    }

    // 승패 판정 함수 (플레이어 죽음 -> 패배, 플레이어만 남음 -> 승리)
    pub fn check_result(&self) -> Option<bool> {
        let player = self.worms.iter().find(|w| w.is_player);
        match player {
            Some(p) => {
                if !p.alive { return Some(false); }
            }
            None => return Some(false),
        }
        
        let alive_count = self.worms.iter().filter(|w| w.alive).count();
        if alive_count <= 1 { return Some(true); }

        None
    }
}