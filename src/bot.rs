use crate::{input::InputState, world::World};

fn decide(world: &World) -> InputState {
    // Avoid nearest asteroid first (turn/thrust)
    // Dash if nearby Small clusters (does density matter?)
    // Steer & Fire toward nearest asteroid or its trajectory (do we prioritize by size?)
    InputState {
        ..Default::default()
    }
}
