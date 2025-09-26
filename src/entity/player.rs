use macroquad::prelude::*;

use crate::{ENTITY_SIZE, camera::OrthoCamera, entity::entity_impl::Entity};

fn convert_player_position(player: &Player) -> Vec3 {
    vec3(player.position.x - 0.5, 0.5, player.position.y - 0.5)
}

#[derive(Debug)]
pub struct Player {
    position: Vec2,
}

impl Player {
    pub fn new() -> Self {
        Self {
            position: vec2(0.0, 0.0),
        }
    }
}

impl Entity for Player {
    fn draw(&self) {
        let player_position = convert_player_position(self);
        draw_cube(player_position, ENTITY_SIZE, None, BLUE);
        draw_cube_wires(player_position, ENTITY_SIZE, BLACK);
    }

    fn update(&mut self, camera: &OrthoCamera) {
        if is_mouse_button_down(MouseButton::Left) {
            info!("Mouse ray: {:?}", camera.cast_ray());
        }
    }
}
