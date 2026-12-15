//! State and thumbnail caches for the Alphas, Decals, and Smart Materials shelf tabs.

use std::collections::HashMap;

use crate::alpha_catalog::{build_alpha_catalog, AlphaCategory, CatalogAlpha};
use crate::decal_catalog::{build_decal_catalog, CatalogDecal, DecalCategory};
use crate::smart_material_catalog::{
    build_smart_material_catalog, CatalogSmartMaterial, SmartMatCategory,
};

pub struct ShelfCatalogState {
    pub alphas: Vec<CatalogAlpha>,
    pub alpha_category: Option<AlphaCategory>,
    pub alpha_query: String,
    pub active_alpha_id: Option<usize>,
    pub alpha_thumbs: HashMap<usize, egui::TextureHandle>,
    pub decals: Vec<CatalogDecal>,
    pub decal_category: Option<DecalCategory>,
    pub decal_query: String,
    pub active_decal_id: Option<usize>,
    pub decal_thumbs: HashMap<usize, egui::TextureHandle>,
    pub smart_mats: Vec<CatalogSmartMaterial>,
    pub smart_mat_category: Option<SmartMatCategory>,
    pub smart_mat_query: String,
    pub active_smart_mat_id: Option<usize>,
    pub smart_mat_thumbs: HashMap<usize, egui::TextureHandle>,
}

impl Default for ShelfCatalogState {
    fn default() -> Self {
        Self {
            alphas: build_alpha_catalog(),
            alpha_category: None,
            alpha_query: String::new(),
            active_alpha_id: None,
            alpha_thumbs: HashMap::new(),
            decals: build_decal_catalog(),
            decal_category: None,
            decal_query: String::new(),
            active_decal_id: None,
            decal_thumbs: HashMap::new(),
            smart_mats: build_smart_material_catalog(),
            smart_mat_category: None,
            smart_mat_query: String::new(),
            active_smart_mat_id: None,
            smart_mat_thumbs: HashMap::new(),
        }
    }
}
