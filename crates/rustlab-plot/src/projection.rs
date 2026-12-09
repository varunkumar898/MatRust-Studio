//! Shared orthographic 3D projection and surface quad decomposition.
//!
//! These pure functions are the single source of truth for 3D geometry:
//! [`crate::to_svg`] uses them for deterministic SVG output, and the desktop
//! painter uses them for interactive egui rendering. One implementation means
//! the GUI and the exported SVG cannot drift apart.

use crate::{Camera, Line3D, Surface};

/// Screen-space projection of one 3D data point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedPoint {
    pub x: f64,
    pub y: f64,
    /// Painter's-algorithm depth: larger values are farther from the viewer.
    pub depth: f64,
}

/// One projected quad of a surface mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedQuad {
    /// Mean depth of the four corners; larger is farther away.
    pub depth: f64,
    /// Mean data-space height, used to look up the colormap.
    pub avg_z: f64,
    /// Corners in `(i, j)`, `(i+1, j)`, `(i+1, j+1)`, `(i, j+1)` order.
    pub points: [ProjectedPoint; 4],
}

/// Axis limits packed as `(x, y, z)` ranges.
pub type AxisLimits = ([f64; 2], [f64; 2], [f64; 2]);

/// Project a 3D data point onto a 2D screen rect.
///
/// `rect` is `(x0, y0, width, height)` in screen pixels. The point is first
/// normalized into the `[-1, 1]` cube described by `limits`, then rotated by
/// the camera azimuth and tilted by its elevation.
#[allow(clippy::too_many_arguments)]
pub fn project_point(
    x: f64,
    y: f64,
    z: f64,
    limits: AxisLimits,
    camera: &Camera,
    rect: (f64, f64, f64, f64),
) -> ProjectedPoint {
    let ([x_min, x_max], [y_min, y_max], [z_min, z_max]) = limits;
    let (x0, y0, width, height) = rect;

    let xn = if (x_max - x_min).abs() < 1e-12 {
        0.0
    } else {
        2.0 * (x - x_min) / (x_max - x_min) - 1.0
    };
    let yn = if (y_max - y_min).abs() < 1e-12 {
        0.0
    } else {
        2.0 * (y - y_min) / (y_max - y_min) - 1.0
    };
    let zn = if (z_max - z_min).abs() < 1e-12 {
        0.0
    } else {
        2.0 * (z - z_min) / (z_max - z_min) - 1.0
    };

    let az = camera.azimuth.to_radians();
    let el = camera.elevation.to_radians();
    let (ca, sa) = (az.cos(), az.sin());
    let (ce, se) = (el.cos(), el.sin());

    // Rotate around Z by azimuth.
    let x1 = xn * ca - yn * sa;
    let y1 = xn * sa + yn * ca;
    let z1 = zn;

    // Tilt by elevation: screen y combines y1 (depth) and z1 (height).
    let sx = x1;
    let sy = y1 * se - z1 * ce;
    let depth = y1 * ce + z1 * se; // larger = farther from viewer

    ProjectedPoint {
        x: x0 + (sx + 1.0) / 2.0 * width,
        y: y0 + height - (sy + 1.0) / 2.0 * height,
        depth,
    }
}

/// Decompose a surface mesh into projected quads.
///
/// The surface stores `rows * cols` samples; element `(i, j)` is at index
/// `i + j * cols`. Returns an empty vector for degenerate meshes.
pub fn project_surface(
    surface: &Surface,
    limits: AxisLimits,
    camera: &Camera,
    rect: (f64, f64, f64, f64),
) -> Vec<ProjectedQuad> {
    if surface.rows < 2 || surface.cols < 2 {
        return Vec::new();
    }
    let idx = |i: usize, j: usize| i + j * surface.cols;
    let mut quads = Vec::with_capacity((surface.rows - 1) * (surface.cols - 1));
    for j in 0..surface.rows - 1 {
        for i in 0..surface.cols - 1 {
            let project = |i: usize, j: usize| {
                project_point(
                    surface.x[idx(i, j)],
                    surface.y[idx(i, j)],
                    surface.z[idx(i, j)],
                    limits,
                    camera,
                    rect,
                )
            };
            let points = [
                project(i, j),
                project(i + 1, j),
                project(i + 1, j + 1),
                project(i, j + 1),
            ];
            let depth = points.iter().map(|p| p.depth).sum::<f64>() / 4.0;
            let avg_z = (surface.z[idx(i, j)]
                + surface.z[idx(i + 1, j)]
                + surface.z[idx(i + 1, j + 1)]
                + surface.z[idx(i, j + 1)])
                / 4.0;
            quads.push(ProjectedQuad {
                depth,
                avg_z,
                points,
            });
        }
    }
    quads
}

/// Project a 3D polyline, stopping at any index where a coordinate is not
/// finite so NaN-delimited trajectories break cleanly.
pub fn project_line3d(
    line: &Line3D,
    limits: AxisLimits,
    camera: &Camera,
    rect: (f64, f64, f64, f64),
) -> Vec<ProjectedPoint> {
    let n = line.x.len().min(line.y.len()).min(line.z.len());
    let mut points = Vec::with_capacity(n);
    for i in 0..n {
        let (x, y, z) = (line.x[i], line.y[i], line.z[i]);
        if x.is_finite() && y.is_finite() && z.is_finite() {
            points.push(project_point(x, y, z, limits, camera, rect));
        }
    }
    points
}

/// Sort quads back-to-front for painter's-algorithm rendering.
///
/// The sort is stable, so ties keep mesh insertion order and output stays
/// deterministic across platforms.
pub fn sort_quads_back_to_front(quads: &mut [ProjectedQuad]) {
    quads.sort_by(|a, b| {
        b.depth
            .partial_cmp(&a.depth)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> AxisLimits {
        ([0.0, 10.0], [0.0, 10.0], [0.0, 10.0])
    }

    #[test]
    fn center_point_maps_to_rect_center() {
        let p = project_point(
            5.0,
            5.0,
            5.0,
            limits(),
            &Camera {
                azimuth: 0.0,
                elevation: 90.0,
            },
            (100.0, 50.0, 200.0, 100.0),
        );
        assert!((p.x - 200.0).abs() < 1e-9, "x={}", p.x);
        assert!((p.y - 100.0).abs() < 1e-9, "y={}", p.y);
    }

    #[test]
    fn projection_is_deterministic() {
        let cam = Camera::default();
        let a = project_point(1.0, 2.0, 3.0, limits(), &cam, (0.0, 0.0, 300.0, 200.0));
        let b = project_point(1.0, 2.0, 3.0, limits(), &cam, (0.0, 0.0, 300.0, 200.0));
        assert_eq!(a, b);
    }

    #[test]
    fn surface_quads_match_grid_size_and_sort_far_first() {
        let rows = 4;
        let cols = 5;
        let mut x = Vec::new();
        let mut y = Vec::new();
        let mut z = Vec::new();
        for j in 0..rows {
            for i in 0..cols {
                x.push(i as f64);
                y.push(j as f64);
                z.push((i + j) as f64);
            }
        }
        let surface = Surface::new("s", rows, cols, x, y, z);
        let mut quads = project_surface(
            &surface,
            ([0.0, 4.0], [0.0, 3.0], [0.0, 6.0]),
            &Camera::default(),
            (0.0, 0.0, 400.0, 400.0),
        );
        assert_eq!(quads.len(), (rows - 1) * (cols - 1));
        sort_quads_back_to_front(&mut quads);
        assert!(quads.windows(2).all(|pair| pair[0].depth >= pair[1].depth));
    }

    #[test]
    fn degenerate_surface_has_no_quads() {
        let surface = Surface::new("s", 1, 1, vec![0.0], vec![0.0], vec![0.0]);
        assert!(project_surface(
            &surface,
            limits(),
            &Camera::default(),
            (0.0, 0.0, 100.0, 100.0)
        )
        .is_empty());
    }

    #[test]
    fn line3d_skips_non_finite_samples() {
        let line = Line3D::new(
            "l",
            vec![1.0, f64::NAN, 3.0],
            vec![1.0, 2.0, 3.0],
            vec![1.0, 2.0, 3.0],
        );
        let pts = project_line3d(
            &line,
            limits(),
            &Camera::default(),
            (0.0, 0.0, 100.0, 100.0),
        );
        assert_eq!(pts.len(), 2);
    }
}
