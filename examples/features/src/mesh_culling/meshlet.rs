//! Builds a procedural mesh and splits it into meshlets.

use std::f32::consts::TAU;

use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Vec3, Vec4};

/// The limits of a meshlet. They must match `@vertices` and `@primitives` in the shader.
pub const MAX_VERTICES: usize = 64;
pub const MAX_TRIANGLES: usize = 124;

/// Triangles are generated in square tiles of this many quads per side. A tile has
/// 64 vertices and 98 triangles, so it becomes one compact meshlet.
const TILE: u32 = 7;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: Vec3,
    _pad0: f32,
    pub normal: Vec3,
    _pad1: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Meshlet {
    pub sphere: Vec4,
    pub cone: Vec4,
    pub vertex_offset: u32,
    pub vertex_count: u32,
    pub triangle_offset: u32,
    pub triangle_count: u32,
}

#[derive(Default)]
pub struct Meshlets {
    pub meshlets: Vec<Meshlet>,
    pub vertices: Vec<Vertex>,
    pub meshlet_vertices: Vec<u32>,
    pub meshlet_triangles: Vec<u32>,
}

impl Meshlets {
    /// Adds a bumpy torus with `major * minor` tiles. Returns the range of its meshlets
    /// as the first one and the count.
    pub fn add_torus(&mut self, major: u32, minor: u32) -> [u32; 2] {
        let (columns, rows) = (major * TILE, minor * TILE);
        let tilt = Mat3::from_rotation_x(0.6);
        let position = |u: f32, v: f32| {
            let (u, v) = (u * TAU, v * TAU);
            let radius = 0.45 + 0.07 * (6.0 * u).sin() * (3.0 * v).cos();
            let ring = 1.0 + radius * v.cos();
            tilt * Vec3::new(ring * u.cos(), radius * v.sin(), ring * u.sin())
        };

        let base = self.vertices.len() as u32;
        for row in 0..rows {
            for column in 0..columns {
                let (u, v) = (column as f32 / columns as f32, row as f32 / rows as f32);
                let e = 1e-3;
                let along_u = position(u + e, v) - position(u - e, v);
                let along_v = position(u, v + e) - position(u, v - e);
                self.vertices.push(Vertex {
                    position: position(u, v),
                    _pad0: 0.0,
                    normal: along_v.cross(along_u).normalize(),
                    _pad1: 0.0,
                });
            }
        }

        let index = |column: u32, row: u32| base + (row % rows) * columns + column % columns;
        let mut indices = Vec::new();
        for tile_row in 0..minor {
            for tile_column in 0..major {
                for row in tile_row * TILE..(tile_row + 1) * TILE {
                    for column in tile_column * TILE..(tile_column + 1) * TILE {
                        let a = index(column, row);
                        let b = index(column + 1, row);
                        let c = index(column + 1, row + 1);
                        let d = index(column, row + 1);
                        // Counter-clockwise, seen from outside.
                        indices.extend([a, c, b, a, d, c]);
                    }
                }
            }
        }

        let first = self.meshlets.len() as u32;
        self.split(&indices);
        [first, self.meshlets.len() as u32 - first]
    }

    /// Splits a triangle list into meshlets, by filling one meshlet after another in the
    /// order of the triangles. The result is only as good as that order. Libraries like
    /// meshoptimizer do much better on arbitrary meshes.
    fn split(&mut self, indices: &[u32]) {
        let mut vertices = Vec::with_capacity(MAX_VERTICES);
        let mut triangles = Vec::with_capacity(MAX_TRIANGLES);
        for triangle in indices.chunks_exact(3) {
            let new = triangle.iter().filter(|i| !vertices.contains(*i)).count();
            if vertices.len() + new > MAX_VERTICES || triangles.len() == MAX_TRIANGLES {
                self.push(&vertices, &triangles);
                vertices.clear();
                triangles.clear();
            }
            let local = [0, 1, 2].map(|corner| {
                let index = triangle[corner];
                let local = vertices.iter().position(|&v| v == index);
                local.unwrap_or_else(|| {
                    vertices.push(index);
                    vertices.len() - 1
                }) as u8
            });
            triangles.push(local);
        }
        self.push(&vertices, &triangles);
    }

    fn push(&mut self, vertices: &[u32], triangles: &[[u8; 3]]) {
        let position = |local: u8| self.vertices[vertices[local as usize] as usize].position;

        let positions = || (0..vertices.len()).map(|i| position(i as u8));
        let min = positions().fold(Vec3::MAX, Vec3::min);
        let max = positions().fold(Vec3::MIN, Vec3::max);
        let center = (min + max) / 2.0;
        let radius = positions().map(|p| p.distance(center)).fold(0.0, f32::max);

        let normals: Vec<Vec3> = triangles
            .iter()
            .map(|&[a, b, c]| {
                (position(b) - position(a))
                    .cross(position(c) - position(a))
                    .normalize()
            })
            .collect();
        let axis = normals.iter().sum::<Vec3>().normalize_or_zero();
        // The cosine of the half angle of the cone.
        let min_dot = normals.iter().map(|n| n.dot(axis)).fold(1.0, f32::min);
        // A cone of 90 degrees or more can't be culled. With a cutoff of 1, the test
        // in the shader never passes.
        let cutoff = if min_dot > 0.0 {
            (1.0 - min_dot * min_dot).sqrt()
        } else {
            1.0
        };

        self.meshlets.push(Meshlet {
            sphere: center.extend(radius),
            cone: axis.extend(cutoff),
            vertex_offset: self.meshlet_vertices.len() as u32,
            vertex_count: vertices.len() as u32,
            triangle_offset: self.meshlet_triangles.len() as u32,
            triangle_count: triangles.len() as u32,
        });
        self.meshlet_vertices.extend_from_slice(vertices);
        self.meshlet_triangles.extend(
            triangles
                .iter()
                .map(|&[a, b, c]| u32::from_le_bytes([a, b, c, 0])),
        );
    }
}
