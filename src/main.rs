mod camera;
mod context;
mod entity;

use macroquad::prelude::*;

use crate::{context::Context, entity::Player};

const ENTITY_SIZE: Vec3 = vec3(1.0, 1.0, 1.0);

fn window_conf() -> Conf {
    Conf {
        window_title: "Macroquad POC".to_owned(),
        sample_count: 4, // <-- enables 4x MSAA
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = Context::new();

    let mut player = Player::new();
    app.add_entity(&mut player);

    loop {
        app.update();
        app.draw().await;
    }
}
