use glam::camera::rh::{proj::directx, view};
use glam::{DVec3, Mat4, Vec3};

/// Free camera. World position in `f64`; rendering is relative to the camera so that
/// precision stays perfect even millions of blocks away from the origin.
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub position: DVec3,
    /// Radians. 0 looks toward -Z (north), increasing toward +X (east).
    pub yaw: f32,
    /// Radians. Positive looks up.
    pub pitch: f32,
    pub fov_y_degrees: f32,
    /// Multiplies the field of view for effects (sprinting widens it); 1 = none.
    pub zoom: f32,
    /// Radians the view tilts up or down for a hit, drawn only (aiming ignores it).
    pub shake: f32,
}

const MAX_PITCH: f32 = 89.9_f32 * std::f32::consts::PI / 180.0;
const NEAR_PLANE: f32 = 0.05;

impl Camera {
    pub fn new(position: DVec3, yaw_degrees: f32, pitch_degrees: f32, fov_y_degrees: f32) -> Self {
        let mut camera = Self {
            position,
            yaw: yaw_degrees.to_radians(),
            pitch: 0.0,
            fov_y_degrees,
            zoom: 1.0,
            shake: 0.0,
        };
        camera.rotate(0.0, pitch_degrees.to_radians());
        camera
    }

    pub fn rotate(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw = (self.yaw + delta_yaw).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + delta_pitch).clamp(-MAX_PITCH, MAX_PITCH);
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        Vec3::new(cos_pitch * sin_yaw, sin_pitch, -cos_pitch * cos_yaw)
    }

    /// Where the right hand of who looks is, near enough.
    pub fn hand(&self) -> DVec3 {
        let side = self.flat_right() * 0.35 + self.flat_forward() * 0.3;
        self.position + side.as_dvec3() - DVec3::Y * 0.55
    }

    /// Horizontal forward, ignoring pitch (movement stays level when looking down).
    pub fn flat_forward(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        Vec3::new(sin_yaw, 0.0, -cos_yaw)
    }

    pub fn flat_right(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        Vec3::new(cos_yaw, 0.0, sin_yaw)
    }

    /// View-projection with the camera at the origin, reverse-Z and an infinite far plane.
    /// wgpu uses the DirectX clip-space convention (depth 0..1, Y up) on every backend.
    pub fn view_projection(&self, aspect_ratio: f32) -> Mat4 {
        let shaken = Self {
            pitch: (self.pitch + self.shake).clamp(-MAX_PITCH, MAX_PITCH),
            ..*self
        };
        let view = view::look_to_mat4(Vec3::ZERO, shaken.forward(), Vec3::Y);
        let projection = directx::perspective_infinite_reverse(
            field_of_view(self.fov_y_degrees * self.zoom),
            aspect_ratio.max(0.01),
            NEAR_PLANE,
        );
        projection * view
    }

    /// How many times larger than without `zoom` things look; 1 when it widens the view.
    pub fn magnification(&self) -> f32 {
        let half = |degrees: f32| (field_of_view(degrees) / 2.0).tan();
        (half(self.fov_y_degrees) / half(self.fov_y_degrees * self.zoom)).max(1.0)
    }

    /// Converts a world position to camera-relative coordinates for the GPU.
    pub fn relative(&self, world: DVec3) -> Vec3 {
        (world - self.position).as_vec3()
    }
}

/// In radians, within what can be drawn.
fn field_of_view(degrees: f32) -> f32 {
    degrees.clamp(1.0, 170.0).to_radians()
}

/// Field of view of the player's own arms, whatever that of the world.
const HAND_FOV: f32 = 65.0;
/// Screens narrower than this (width over height) see the arms from farther.
const HAND_ASPECT: f32 = 1.6;

/// Projection of what is before the eyes, looking at -Z.
pub fn hand_projection(aspect_ratio: f32) -> Mat4 {
    let aspect = aspect_ratio.max(0.01);
    let half = (HAND_FOV.to_radians() / 2.0).tan() * (HAND_ASPECT / aspect).max(1.0);
    directx::perspective_infinite_reverse(2.0 * half.atan(), aspect, NEAR_PLANE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-5
    }

    #[test]
    fn yaw_zero_looks_north_and_ninety_looks_east() {
        let north = Camera::new(DVec3::ZERO, 0.0, 0.0, 70.0);
        assert!(close(north.forward(), Vec3::NEG_Z));
        assert!(close(north.flat_right(), Vec3::X));
        let east = Camera::new(DVec3::ZERO, 90.0, 0.0, 70.0);
        assert!(close(east.forward(), Vec3::X));
    }

    #[test]
    fn pitch_is_clamped() {
        let mut camera = Camera::new(DVec3::ZERO, 0.0, 0.0, 70.0);
        camera.rotate(0.0, 10.0);
        assert!(camera.forward().y > 0.999 && camera.forward().y < 1.0);
    }

    #[test]
    fn a_narrower_view_magnifies() {
        let mut camera = Camera::new(DVec3::ZERO, 0.0, 0.0, 90.0);
        assert_eq!(camera.magnification(), 1.0);
        camera.zoom = 0.5;
        let expected = 1.0 / (std::f32::consts::FRAC_PI_8).tan();
        assert!((camera.magnification() - expected).abs() < 1e-4);
        camera.zoom = 1.1;
        assert_eq!(camera.magnification(), 1.0, "sprinting");
    }

    #[test]
    fn relative_position_is_precise_far_from_origin() {
        let camera = Camera::new(
            DVec3::new(9_999_999.5, 100.0, -9_999_999.25),
            0.0,
            0.0,
            70.0,
        );
        let relative = camera.relative(DVec3::new(10_000_000.0, 101.0, -10_000_000.0));
        assert!(close(relative, Vec3::new(0.5, 1.0, -0.75)));
    }
}
