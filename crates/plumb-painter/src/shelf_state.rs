//! State and thumbnail caches for the Alphas, Decals, and Smart Materials shelf tabs.

use std::collections::HashMap;

use crate::alpha_catalog::{build_alpha_catalog, AlphaCategory, CatalogAlpha};
use crate::decal_catalog::{build_decal_catalog, CatalogDecal, DecalCategory};
use crate::smart_material_catalog::{
    build_smart_material_catalog, CatalogSmartMaterial, SmartMatCategory,
};
use crate::user_library::{default_library_root, scan_user_library, UserLibraryIndex};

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
    pub user_lib: UserLibraryIndex,
    pub user_thumbs: HashMap<String, egui::TextureHandle>,
    pub stencil_preview: Option<(String, egui::TextureHandle)>,
    pub brush_presets: Vec<crate::brush_presets::BrushPreset>,
    pub active_submesh_slot: Option<usize>,
    pub picking_material_id: bool,
    pub id_pick_tolerance: f32,
    pub virtual_udim_pages: render_viewport::VirtualUdimPageTable,
    pub dragging_material_id: Option<usize>,
    pub dragging_smart_mat_id: Option<usize>,
}

impl Default for ShelfCatalogState {
    fn default() -> Self {
        let root = default_library_root();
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
            user_lib: scan_user_library(&root),
            user_thumbs: HashMap::new(),
            stencil_preview: None,
            brush_presets: crate::brush_presets::default_brush_presets(),
            active_submesh_slot: None,
            picking_material_id: false,
            id_pick_tolerance: 0.14,
            virtual_udim_pages: render_viewport::VirtualUdimPageTable::new(8),
            dragging_material_id: None,
            dragging_smart_mat_id: None,
        }
    }
}

impl ShelfCatalogState {
    pub fn refresh_user_library(&mut self) {
        let root = default_library_root();
        self.user_lib = scan_user_library(&root);
    }
}
