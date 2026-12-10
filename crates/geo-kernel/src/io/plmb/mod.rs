//! Native `.plmb` binary project container codec.

mod decode;
mod encode;

pub use encode::{
    calculate_crc32, PlmbMetadata, PlmbVersion, PLMB_MAGIC, PLMB_VERSION_MAJOR,
    PLMB_VERSION_MINOR, PLMB_VERSION_PATCH,
};
