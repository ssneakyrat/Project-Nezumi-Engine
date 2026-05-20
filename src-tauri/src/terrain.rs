use noise::{NoiseFn, Perlin};
use crate::mesh::Vertex;

pub struct TerrainMap {
    pub width: usize,
    pub depth: usize,
    pub scale: f32,
    pub heights: Vec<f32>,
}

impl TerrainMap {
    pub fn generate(width: usize, depth: usize, scale: f32) -> Self {
        let perlin = Perlin::new(42); // Fixed seed for reproducible terrain
        let mut heights = Vec::with_capacity(width * depth);

        for z in 0..depth {
            for x in 0..width {
                // Center the noise coordinates
                let nx = (x as f32 - width as f32 / 2.0) * 0.06;
                let nz = (z as f32 - depth as f32 / 2.0) * 0.06;
                
                // Multi-octave Perlin noise for natural terrain roughness
                let e = 1.0 * perlin.get([nx as f64, nz as f64])
                      + 0.5 * perlin.get([2.0 * nx as f64, 2.0 * nz as f64])
                      + 0.25 * perlin.get([4.0 * nx as f64, 4.0 * nz as f64]);
                
                // Scale elevation
                let height = (e as f32) * 2.5;
                heights.push(height);
            }
        }

        Self { width, depth, scale, heights }
    }

    pub fn generate_flat(width: usize, depth: usize, scale: f32) -> Self {
        let heights = vec![0.0; width * depth];
        Self { width, depth, scale, heights }
    }

    pub fn get_height(&self, x: usize, z: usize) -> f32 {
        self.heights[z * self.width + x]
    }

    pub fn generate_mesh(&self) -> (Vec<Vertex>, Vec<u16>) {
        let mut vertices = Vec::with_capacity(self.width * self.depth);
        
        // 1. Generate vertices with positions and elevation-based colors
        for z in 0..self.depth {
            for x in 0..self.width {
                let h = self.get_height(x, z);
                let pos_x = (x as f32 - self.width as f32 / 2.0) * self.scale;
                let pos_z = (z as f32 - self.depth as f32 / 2.0) * self.scale;
                
                // Uniform base terrain color (neutral green)
                let color = [0.3, 0.55, 0.35];

                // UV coordinates with tiling factor 10.0
                let uv_x = x as f32 / (self.width - 1) as f32 * 10.0;
                let uv_y = z as f32 / (self.depth - 1) as f32 * 10.0;

                vertices.push(Vertex {
                    position: [pos_x, h, pos_z],
                    color,
                    normal: [0.0, 1.0, 0.0], // Temporary, will compute smooth normals below
                    uv: [uv_x, uv_y],
                    splat_weights_0: [0.0, 0.0, 0.0, 0.0], // Computed in second pass below
                    splat_weights_1: [0.0, 0.0],
                });
            }
        }

        // 2. Generate indices
        let mut indices = Vec::new();
        for z in 0..(self.depth - 1) {
            for x in 0..(self.width - 1) {
                let top_left = (z * self.width + x) as u16;
                let top_right = top_left + 1;
                let bottom_left = ((z + 1) * self.width + x) as u16;
                let bottom_right = bottom_left + 1;

                // Triangle 1
                indices.push(top_left);
                indices.push(bottom_left);
                indices.push(top_right);

                // Triangle 2
                indices.push(top_right);
                indices.push(bottom_left);
                indices.push(bottom_right);
            }
        }

        // 3. Compute smooth vertex normals by accumulating face normals
        let mut normal_sums = vec![glam::Vec3::ZERO; vertices.len()];
        for i in (0..indices.len()).step_by(3) {
            let i0 = indices[i] as usize;
            let i1 = indices[i+1] as usize;
            let i2 = indices[i+2] as usize;

            let v0 = glam::Vec3::from(vertices[i0].position);
            let v1 = glam::Vec3::from(vertices[i1].position);
            let v2 = glam::Vec3::from(vertices[i2].position);

            let edge1 = v1 - v0;
            let edge2 = v2 - v0;
            let normal = edge1.cross(edge2); // Area-weighted normal

            normal_sums[i0] += normal;
            normal_sums[i1] += normal;
            normal_sums[i2] += normal;
        }

        for (i, vert) in vertices.iter_mut().enumerate() {
            let n = normal_sums[i].normalize_or(glam::Vec3::Y);
            vert.normal = [n.x, n.y, n.z];

            // Set 100% weight on the first texture layer (index 0)
            vert.splat_weights_0 = [1.0, 0.0, 0.0, 0.0];
            vert.splat_weights_1 = [0.0, 0.0];
        }

        (vertices, indices)
    }
}
