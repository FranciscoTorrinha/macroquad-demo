use macroquad::prelude::*;

const ZOOM_SENSITIVITY: f32 = 5.0;
const ROTATION_SENSITIVITY: f32 = 1.0;

fn zoom_camera(camera: &mut Camera3D, zoom_factor: f32) {
    let pt = (camera.target - camera.position).normalize();
    let temp_pos = camera.position + pt * zoom_factor;

    // This ensure we never go underneath the map
    if temp_pos.y <= 2.0 {
        return;
    }

    camera.position = temp_pos;
}

fn rotate_camera(camera: &mut Camera3D, degrees: f32) {
    let rads = degrees.to_radians();
    let rotation_matrix = Mat4::from_rotation_y(rads);

    let rotated_position =
        rotation_matrix * vec4(camera.position.x, camera.position.y, camera.position.z, 0.0);

    camera.position = vec3(rotated_position.x, rotated_position.y, rotated_position.z);
}

#[derive(Debug)]
pub struct OrthoCamera {
    inner: Camera3D,
}

impl OrthoCamera {
    pub fn new() -> Self {
        Self {
            inner: Camera3D {
                position: vec3(-20., 15., 0.),
                up: vec3(0., 1., 0.),
                target: vec3(0., 0., 0.),
                ..Default::default()
            },
        }
    }

    pub fn bind(&self) {
        set_camera(&self.inner);
    }

    pub fn update(&mut self) {
        let (_, scroll_y) = mouse_wheel();

        if scroll_y != 0.0 {
            zoom_camera(&mut self.inner, scroll_y * ZOOM_SENSITIVITY);
        }

        if is_key_down(KeyCode::D) {
            rotate_camera(&mut self.inner, ROTATION_SENSITIVITY);
        }

        if is_key_down(KeyCode::A) {
            rotate_camera(&mut self.inner, -ROTATION_SENSITIVITY);
        }
    }

    pub fn cast_ray(&self) {
        let position = self.inner.position;
        let direction = self.inner.target.normalize();
    }
}
