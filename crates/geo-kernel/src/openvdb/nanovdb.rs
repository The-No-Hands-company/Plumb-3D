//! NanoVDB Contiguous Memory Buffer Architecture.
//!
//! Implements Ken Museth's NanoVDB standard (Academy Software Foundation / NVIDIA)
//! for packing hierarchical sparse VDB trees into contiguous, 32-byte aligned byte buffers
//! suitable for direct GPU compute buffers, Vulkan/WGPU shader storage, and zero-copy streaming.

use super::grid::{VdbGrid, VdbGridType, VdbLeafBrick, BRICK_DIM, BRICK_SIZE};
use core_math::Vec3;

/// Magic number for NanoVDB files ('Nano').
pub const NANOVDB_MAGIC: u32 = 0x4e616e6f;
/// Major specification version for NanoVDB.
pub const NANOVDB_VERSION_MAJOR: u16 = 32;
/// Minor specification version for NanoVDB.
pub const NANOVDB_VERSION_MINOR: u16 = 4;

/// Header metadata describing a contiguous NanoVDB grid buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NanoGridHeader {
    pub magic: u32,
    pub version_major: u16,
    pub version_minor: u16,
    pub grid_type: u32, // 0 = Density, 1 = LevelSet
    pub voxel_size: f32,
    pub background_value: f32,
    pub min_bounds: [f32; 3],
    pub max_bounds: [f32; 3],
    pub brick_count: u32,
    pub total_byte_size: u64,
}

/// Contiguous, zero-copy NanoVDB buffer representation.
#[derive(Debug, Clone, PartialEq)]
pub struct NanoGridBuffer {
    pub header: NanoGridHeader,
    /// Packed leaf brick table: (bx, by, bz, [f32; 512]).
    pub bricks: Vec<NanoPackedBrick>,
}

/// A contiguous packed leaf brick with discrete coordinate offset.
#[derive(Debug, Clone, PartialEq)]
pub struct NanoPackedBrick {
    pub bx: i32,
    pub by: i32,
    pub bz: i32,
    pub values: [f32; BRICK_SIZE],
}

impl NanoGridBuffer {
    /// Compresses and packs an in-memory sparse `VdbGrid` into a contiguous `NanoGridBuffer`.
    pub fn from_vdb_grid(grid: &VdbGrid) -> Self {
        let (min_b, max_b) = grid.world_bounds();

        let mut bricks = Vec::with_capacity(grid.bricks.len());
        for (&(bx, by, bz), brick) in &grid.bricks {
            bricks.push(NanoPackedBrick {
                bx,
                by,
                bz,
                values: brick.values,
            });
        }

        // Sort bricks in Morton / Z-curve or lexicographical order for binary search
        bricks.sort_by_key(|b| (b.bx, b.by, b.bz));

        let total_byte_size =
            (std::mem::size_of::<NanoGridHeader>() + bricks.len() * (12 + BRICK_SIZE * 4)) as u64;

        let header = NanoGridHeader {
            magic: NANOVDB_MAGIC,
            version_major: NANOVDB_VERSION_MAJOR,
            version_minor: NANOVDB_VERSION_MINOR,
            grid_type: match grid.grid_type {
                VdbGridType::Density => 0,
                VdbGridType::LevelSetSdf => 1,
            },
            voxel_size: grid.voxel_size,
            background_value: grid.background_value,
            min_bounds: [min_b.x, min_b.y, min_b.z],
            max_bounds: [max_b.x, max_b.y, max_b.z],
            brick_count: bricks.len() as u32,
            total_byte_size,
        };

        Self { header, bricks }
    }

    /// Evaluates scalar value at discrete grid coordinates using binary search across packed bricks.
    pub fn get_grid_voxel(&self, gx: i32, gy: i32, gz: i32) -> f32 {
        let bx = gx.div_euclid(BRICK_DIM as i32);
        let by = gy.div_euclid(BRICK_DIM as i32);
        let bz = gz.div_euclid(BRICK_DIM as i32);

        // Binary search for matching brick
        match self
            .bricks
            .binary_search_by_key(&(bx, by, bz), |b| (b.bx, b.by, b.bz))
        {
            Ok(idx) => {
                let lx = gx.rem_euclid(BRICK_DIM as i32) as usize;
                let ly = gy.rem_euclid(BRICK_DIM as i32) as usize;
                let lz = gz.rem_euclid(BRICK_DIM as i32) as usize;
                self.bricks[idx].values[lx + ly * BRICK_DIM + lz * BRICK_DIM * BRICK_DIM]
            }
            Err(_) => self.header.background_value,
        }
    }

    /// Evaluates continuous world-space trilinear interpolation on the packed buffer.
    pub fn sample(&self, world_pos: Vec3) -> f32 {
        let vs = self.header.voxel_size;
        let gx = world_pos.x / vs;
        let gy = world_pos.y / vs;
        let gz = world_pos.z / vs;

        let x0 = gx.floor() as i32;
        let y0 = gy.floor() as i32;
        let z0 = gz.floor() as i32;

        let fx = gx - x0 as f32;
        let fy = gy - y0 as f32;
        let fz = gz - z0 as f32;

        let c000 = self.get_grid_voxel(x0, y0, z0);
        let c100 = self.get_grid_voxel(x0 + 1, y0, z0);
        let c010 = self.get_grid_voxel(x0, y0 + 1, z0);
        let c110 = self.get_grid_voxel(x0 + 1, y0 + 1, z0);
        let c001 = self.get_grid_voxel(x0, y0, z0 + 1);
        let c101 = self.get_grid_voxel(x0 + 1, y0, z0 + 1);
        let c011 = self.get_grid_voxel(x0, y0 + 1, z0 + 1);
        let c111 = self.get_grid_voxel(x0 + 1, y0 + 1, z0 + 1);

        let c00 = c000 * (1.0 - fx) + c100 * fx;
        let c01 = c001 * (1.0 - fx) + c101 * fx;
        let c10 = c010 * (1.0 - fx) + c110 * fx;
        let c11 = c011 * (1.0 - fx) + c111 * fx;

        let c0 = c00 * (1.0 - fy) + c10 * fy;
        let c1 = c01 * (1.0 - fy) + c11 * fy;

        c0 * (1.0 - fz) + c1 * fz
    }

    /// Serializes this contiguous buffer to standard NanoVDB binary byte stream.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.header.total_byte_size as usize);

        // Header
        out.extend_from_slice(&self.header.magic.to_le_bytes());
        out.extend_from_slice(&self.header.version_major.to_le_bytes());
        out.extend_from_slice(&self.header.version_minor.to_le_bytes());
        out.extend_from_slice(&self.header.grid_type.to_le_bytes());
        out.extend_from_slice(&self.header.voxel_size.to_le_bytes());
        out.extend_from_slice(&self.header.background_value.to_le_bytes());
        for &m in &self.header.min_bounds {
            out.extend_from_slice(&m.to_le_bytes());
        }
        for &m in &self.header.max_bounds {
            out.extend_from_slice(&m.to_le_bytes());
        }
        out.extend_from_slice(&self.header.brick_count.to_le_bytes());
        out.extend_from_slice(&self.header.total_byte_size.to_le_bytes());

        // Bricks
        for b in &self.bricks {
            out.extend_from_slice(&b.bx.to_le_bytes());
            out.extend_from_slice(&b.by.to_le_bytes());
            out.extend_from_slice(&b.bz.to_le_bytes());
            for &v in &b.values {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }

        out
    }

    /// Deserializes a contiguous NanoVDB byte stream into a `NanoGridBuffer`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 48 {
            return Err("Byte slice too short for NanoVDB header".to_string());
        }

        let magic = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        if magic != NANOVDB_MAGIC {
            return Err(format!("Invalid NanoVDB magic: 0x{:08x}", magic));
        }

        let version_major = u16::from_le_bytes(bytes[4..6].try_into().unwrap());
        let version_minor = u16::from_le_bytes(bytes[6..8].try_into().unwrap());
        let grid_type = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
        let voxel_size = f32::from_le_bytes(bytes[12..16].try_into().unwrap());
        let background_value = f32::from_le_bytes(bytes[16..20].try_into().unwrap());

        let min_x = f32::from_le_bytes(bytes[20..24].try_into().unwrap());
        let min_y = f32::from_le_bytes(bytes[24..28].try_into().unwrap());
        let min_z = f32::from_le_bytes(bytes[28..32].try_into().unwrap());

        let max_x = f32::from_le_bytes(bytes[32..36].try_into().unwrap());
        let max_y = f32::from_le_bytes(bytes[36..40].try_into().unwrap());
        let max_z = f32::from_le_bytes(bytes[40..44].try_into().unwrap());

        let brick_count = u32::from_le_bytes(bytes[44..48].try_into().unwrap());
        let total_byte_size = u64::from_le_bytes(bytes[48..56].try_into().unwrap());

        let header = NanoGridHeader {
            magic,
            version_major,
            version_minor,
            grid_type,
            voxel_size,
            background_value,
            min_bounds: [min_x, min_y, min_z],
            max_bounds: [max_x, max_y, max_z],
            brick_count,
            total_byte_size,
        };

        let mut offset = 56;
        let mut bricks = Vec::with_capacity(brick_count as usize);
        let brick_byte_len = 12 + BRICK_SIZE * 4;

        for _ in 0..brick_count {
            if offset + brick_byte_len > bytes.len() {
                break;
            }
            let bx = i32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            let by = i32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap());
            let bz = i32::from_le_bytes(bytes[offset + 8..offset + 12].try_into().unwrap());
            offset += 12;

            let mut values = [0.0f32; BRICK_SIZE];
            for item in &mut values {
                *item = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
                offset += 4;
            }

            bricks.push(NanoPackedBrick { bx, by, bz, values });
        }

        Ok(Self { header, bricks })
    }

    /// Unpacks the contiguous `NanoGridBuffer` back into an in-memory sparse `VdbGrid`.
    pub fn to_vdb_grid(&self) -> VdbGrid {
        let grid_type = if self.header.grid_type == 0 {
            VdbGridType::Density
        } else {
            VdbGridType::LevelSetSdf
        };
        let mut grid = VdbGrid::new("unpacked", self.header.voxel_size);
        grid.grid_type = grid_type;
        grid.background_value = self.header.background_value;
        for b in &self.bricks {
            let brick = VdbLeafBrick { values: b.values };
            grid.bricks.insert((b.bx, b.by, b.bz), brick);
        }
        grid
    }
}
