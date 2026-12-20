use crate::script_api::{Behaviour, ScriptFrame};

pub struct Script;

impl Behaviour for Script {
    fn update(frame: &mut ScriptFrame) {
        frame.position[0] += frame.dt;
    }
}
