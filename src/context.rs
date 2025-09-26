use macroquad::prelude::*;

use crate::{camera::OrthoCamera, entity::Entity};

#[derive(Debug)]
pub struct Context<'ctx> {
    camera: OrthoCamera,
    entities: Vec<&'ctx mut dyn Entity>,
}

impl<'ctx> Context<'ctx> {
    pub fn new() -> Self {
        Self {
            camera: OrthoCamera::new(),
            entities: vec![],
        }
    }

    pub fn add_entity(&mut self, entity: &'ctx mut dyn Entity) {
        self.entities.push(entity);
    }

    pub fn update(&mut self) {
        self.camera.update();
        self.entities
            .iter_mut()
            .for_each(|entity| entity.update(&self.camera));
    }

    pub async fn draw(&self) {
        clear_background(LIGHTGRAY);

        self.camera.bind();

        draw_plane(vec3(0.0, -0.01, 0.0), vec2(10.0, 10.0), None, WHITE);
        draw_grid(20, 1., BLACK, GRAY);

        self.entities.iter().for_each(|entity| entity.draw());

        next_frame().await;
    }
}
