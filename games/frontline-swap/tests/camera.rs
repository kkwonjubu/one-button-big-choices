//! The direction of the virtual screen (G8 known difference c, as part 7 of Gold Keeper): the
//! camera puts virtual (0, 0) at the top left of its picture area and (960, 540) at the bottom
//! right, and a window point taken to the virtual screen with `to_virtual` comes back to the
//! same window point through the camera and its viewport. No window is needed: only the matrix
//! and the viewport of the camera are used.

use frontline_swap::window::{to_virtual, virtual_camera};
use macroquad::camera::Camera;
use macroquad::math::vec4;

const SIZES: [(f32, f32); 5] = [(960.0, 540.0), (1280.0, 720.0), (844.0, 390.0), (2560.0, 1080.0), (1000.0, 1000.0)];

/// Clip space x and y of a virtual point.
fn clip(cam: &dyn Camera, x: f32, y: f32) -> (f32, f32) {
    let p = cam.matrix() * vec4(x, y, 0.0, 1.0);
    (p.x / p.w, p.y / p.w)
}

#[test]
fn camera_puts_the_virtual_screen_upright_in_its_viewport() {
    for (sw, sh) in SIZES {
        let cam = virtual_camera(sw, sh);
        for ((x, y), want) in [((0.0, 0.0), (-1.0, 1.0)), ((960.0, 540.0), (1.0, -1.0)), ((480.0, 270.0), (0.0, 0.0))] {
            let got = clip(&cam, x, y);
            assert!(
                (got.0 - want.0).abs() < 1e-4 && (got.1 - want.1).abs() < 1e-4,
                "{sw}x{sh}: ({x}, {y}) -> {got:?}, want {want:?}"
            );
        }
        // A grid of window points inside the picture area: to the virtual screen, then through
        // the camera and its viewport (GL: x from the left, y from the bottom) back to the window.
        let (vx, vy, vw, vh) = cam.viewport().expect("a viewport");
        let s = (f64::from(sw) / 960.0).min(f64::from(sh) / 540.0);
        let (ox, oy) = ((f64::from(sw) - 960.0 * s) / 2.0, (f64::from(sh) - 540.0 * s) / 2.0);
        let mut worst = 0.0f64;
        for i in 0..=16 {
            for j in 0..=10 {
                let (wx, wy) = (ox + 960.0 * s * f64::from(i) / 16.0, oy + 540.0 * s * f64::from(j) / 10.0);
                let (x, y) = to_virtual(wx, wy, f64::from(sw), f64::from(sh));
                let (cx, cy) = clip(&cam, x as f32, y as f32);
                let back_x = f64::from(vx) + (f64::from(cx) + 1.0) / 2.0 * f64::from(vw);
                let back_y = f64::from(sh) - (f64::from(vy) + (f64::from(cy) + 1.0) / 2.0 * f64::from(vh));
                let d = (back_x - wx).abs().max((back_y - wy).abs());
                assert!(d <= 0.5, "{sw}x{sh}: window ({wx:.2}, {wy:.2}) comes back at ({back_x:.2}, {back_y:.2})");
                worst = worst.max(d);
            }
        }
        println!(
            "camera {sw}x{sh}: (0,0) -> (-1,1), (960,540) -> (1,-1), (480,270) -> (0,0); viewport {vx},{vy} {vw}x{vh}; 187 window points back within {worst:.3} px"
        );
    }
}
