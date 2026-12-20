// Call this function from the game's update system.
use rustyfur::components::Transform;

pub fn update(transform: &mut Transform, delta_seconds: f32) {
    transform.position.x += delta_seconds;
}
