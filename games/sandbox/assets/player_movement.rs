use crate::script_api::{Behaviour, ScriptFrame};

pub struct Script;

// Скорость в единицах сцены в секунду.
const MOVE_SPEED: f32 = 5.0;

impl Behaviour for Script {
    fn update(frame: &mut ScriptFrame) {
        // Движок передаёт нормализованное направление от WASD или стрелок.
        let [x, y] = frame.movement;
        let distance = MOVE_SPEED * frame.dt;
        frame.position[0] += x * distance;
        frame.position[1] += y * distance;
    }
}
