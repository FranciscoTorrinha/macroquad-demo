use std::fmt::Debug;

use crate::camera::OrthoCamera;

pub trait Entity: Debug {
    fn update(&mut self, camera: &OrthoCamera);
    fn draw(&self);
}
