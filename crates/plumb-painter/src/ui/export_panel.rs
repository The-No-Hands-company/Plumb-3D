//! Export action buttons and file-dialog helpers for PBR maps and GLB props.

use app::state::AppState;
use graph_engine::NodeData;

use crate::export::{
    export_glb_with_painted_maps, export_pbr_maps, export_udim_maps, save_paint_texture,
    MapExportFormat,
};
use crate::painter_state::{
    sync_active_channel_to_viewport, sync_full_pbr_to_viewport, with_session,
};

pub(super) fn draw_export_controls(ui: &mut egui::Ui, state: &mut AppState) {
    let w = ui.available_width();
    if ui
        .add_sized([w, 24.0], egui::Button::new("Sync Full PBR to Viewport"))
        .clicked()
    {
        let ch = state.texture_paint_brush.channel;
        with_session(|session| {
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
        });
        // Warm/validate both GPU compute brush and zero-copy PBR viewport bind-group pipelines.
        let _compute_pass = render_viewport::PainterComputePass::new(&state.renderer.device);
        let pbr_gpu = render_viewport::GpuPbrComputePipeline::new(&state.renderer.device, 64, 64);
        let _bg = pbr_gpu.create_viewport_bind_group(&state.renderer);
        with_session(|session| {
            let w = session.stack.width as u32;
            let h = session.stack.height as u32;
            let n = session.stack.layers.len().clamp(1, 8) as u32;
            let arr = session.layer_array_gpu.get_or_insert_with(|| {
                render_viewport::GpuLayerArrayCompositor::new(&state.renderer.device, w, h, 8)
            });
            for (idx, layer) in session.stack.layers.iter().take(8).enumerate() {
                arr.upload_layer_slice(&state.renderer.queue, idx as u32, layer.albedo.as_rgba8_slice());
            }
            arr.dispatch_composite(&state.renderer.device, &state.renderer.queue, n, 0, 1.0, 1.0);
            let f_pass = session.filter_gpu.get_or_insert_with(|| {
                render_viewport::GpuFilterAndMaskPass::new(&state.renderer.device, w, h)
            });
            f_pass.dispatch(
                &state.renderer.device,
                &state.renderer.queue,
                &arr.out_view,
                &arr.out_view,
                0,
                0.0,
                1.0,
                1.0,
            );
            let udim_arrs = session.udim_arrays_gpu.get_or_insert_with(|| {
                [
                    render_viewport::GpuUdimTextureArray::new(&state.renderer.device, w, h, 8),
                    render_viewport::GpuUdimTextureArray::new(&state.renderer.device, w, h, 8),
                    render_viewport::GpuUdimTextureArray::new(&state.renderer.device, w, h, 8),
                ]
            });
            udim_arrs[0].upload_tile(
                &state.renderer.queue,
                0,
                session.stack.composite_all().albedo.as_rgba8_slice(),
            );
        });
        state.set_status_message("Synced full composited PBR stack + GPU layer-array pipeline");
    }
    if ui
        .add_sized([w, 24.0], egui::Button::new("Sync GPU → Layers (Readback)"))
        .clicked()
    {
        let ch = state.texture_paint_brush.channel;
        let readback_res: Result<(), String> = with_session(|session| {
            crate::gpu_sync::sync_gpu_readback_to_active_layer(state, session)?;
            session.preview_revision = 0;
            session.last_live_pbr_revision = 0;
            sync_active_channel_to_viewport(state, session, ch);
            sync_full_pbr_to_viewport(state, session);
            Ok(())
        });
        match readback_res {
            Ok(()) => state.set_status_message("Read back GPU storage textures into active layer"),
            Err(err) => state.set_status_message(err),
        }
    }
    if ui
        .add_sized([w, 24.0], egui::Button::new("Export PBR + ORM + Unity (PNG)"))
        .clicked()
    {
        trigger_pbr_map_export(state, MapExportFormat::Png);
    }
    if ui
        .add_sized([w, 24.0], egui::Button::new("Export PBR + ORM + Unity (16-bit PNG)"))
        .clicked()
    {
        trigger_pbr_map_export(state, MapExportFormat::Png16);
    }
    if ui
        .add_sized([w, 24.0], egui::Button::new("Export PBR + ORM + Unity (EXR)"))
        .clicked()
    {
        trigger_pbr_map_export(state, MapExportFormat::Exr);
    }
    if ui
        .add_sized([w, 24.0], egui::Button::new("Export All UDIM Tiles (PNG)"))
        .clicked()
    {
        trigger_udim_export(state, MapExportFormat::Png);
    }
    if ui
        .add_sized([w, 26.0], egui::Button::new("Export Game-Ready GLB"))
        .clicked()
    {
        trigger_glb_export(state);
    }
    if ui
        .add_sized([w, 24.0], egui::Button::new("Export Multi-Layer EXR (.exr)"))
        .clicked()
    {
        trigger_multilayer_exr_export(state);
    }
    ui.horizontal(|ui| {
        if ui.small_button("Export .mtlx").clicked() {
            trigger_mtlx_export(state);
        }
        if ui.small_button("Import .mtlx").clicked() {
            trigger_mtlx_import(state);
        }
    });
}

pub(super) fn trigger_pbr_map_export(state: &mut AppState, format: MapExportFormat) {
    let Some(dir) = rfd::FileDialog::new().pick_folder() else {
        return;
    };
    let result = with_session(|session| {
        if session.gpu_resident_mode && session.pbr_gpu.is_some() {
            let _ = crate::gpu_sync::sync_gpu_readback_to_active_layer(state, session);
        }
        let stem = sanitize_stem(&session.export_stem);
        let mut paths = export_pbr_maps(
            &session.stack,
            session.baked_maps.as_ref(),
            &dir,
            &stem,
            format,
            session.normal_strength,
        )?;
        if let Some(ref emi) = session.emissive_map {
            let emi_path = dir.join(format!("{stem}_emissive.{}", format.extension()));
            save_paint_texture(emi, &emi_path, format)?;
            paths.push(emi_path);
        }
        Ok::<Vec<std::path::PathBuf>, String>(paths)
    });
    match result {
        Ok(paths) => state.set_status_message(format!(
            "Exported {} {} maps to {}",
            paths.len(),
            format.extension().to_uppercase(),
            dir.display()
        )),
        Err(err) => state.set_status_message(format!("Export failed: {err}")),
    }
}

pub(super) fn trigger_udim_export(state: &mut AppState, format: MapExportFormat) {
    let Some(dir) = rfd::FileDialog::new().pick_folder() else {
        return;
    };
    let result = with_session(|session| {
        if session.gpu_resident_mode && session.pbr_gpu.is_some() {
            let _ = crate::gpu_sync::sync_gpu_readback_to_active_layer(state, session);
        }
        let active_id = session.udim_tiles.active_tile;
        session
            .udim_tiles
            .tiles
            .insert(active_id, session.stack.clone());
        let stem = sanitize_stem(&session.export_stem);
        export_udim_maps(
            &session.udim_tiles,
            session.baked_maps.as_ref(),
            &dir,
            &stem,
            format,
            session.normal_strength,
        )
    });
    match result {
        Ok(paths) => state.set_status_message(format!(
            "Exported {} UDIM maps to {}",
            paths.len(),
            dir.display()
        )),
        Err(err) => state.set_status_message(format!("UDIM export failed: {err}")),
    }
}

pub(super) fn trigger_glb_export(state: &mut AppState) {
    let Some(sel_id) = state.selected_node else {
        state.set_status_message("Select a mesh before exporting GLB");
        return;
    };
    let Some(mesh) = state.scene.nodes.get(sel_id).and_then(|node| {
        if let NodeData::Mesh { base_mesh, .. } = &node.data {
            Some(base_mesh.clone())
        } else {
            None
        }
    }) else {
        state.set_status_message("Selected node is not a mesh");
        return;
    };
    let stem = with_session(|session| sanitize_stem(&session.export_stem));
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{stem}.glb"))
        .add_filter("glTF Binary", &["glb"])
        .save_file()
    else {
        return;
    };
    let result = with_session(|session| {
        if session.gpu_resident_mode && session.pbr_gpu.is_some() {
            let _ = crate::gpu_sync::sync_gpu_readback_to_active_layer(state, session);
        }
        export_glb_with_painted_maps(&mesh, &session.stack, &stem, &path, session.normal_strength)
    });
    match result {
        Ok(()) => state.set_status_message(format!("Exported painted GLB to {}", path.display())),
        Err(err) => state.set_status_message(format!("GLB export failed: {err}")),
    }
}

pub(super) fn trigger_save_plmb(state: &mut AppState) {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("painted_prop.plmb")
        .add_filter("Plumb Project", &["plmb"])
        .save_file()
    else {
        return;
    };
    let mesh_opt = state.selected_node.and_then(|id| {
        state.scene.nodes.get(id).and_then(|n| {
            if let NodeData::Mesh { base_mesh, .. } = &n.data {
                Some((n.name.clone(), base_mesh.clone()))
            } else {
                None
            }
        })
    });
    if let Some((name, mesh)) = mesh_opt {
        let res = with_session(|s| {
            if s.gpu_resident_mode && s.pbr_gpu.is_some() {
                let _ = crate::gpu_sync::sync_gpu_readback_to_active_layer(state, s);
            }
            crate::plmb_persistence::save_session_to_plmb(&mesh, &name, s, &path)
        });
        match res {
            Ok(()) => state.set_status_message(format!(
                "Saved native .plmb session to {}",
                path.display()
            )),
            Err(err) => state.set_status_message(format!("Save .plmb failed: {err}")),
        }
    }
}

fn trigger_multilayer_exr_export(state: &mut AppState) {
    let stem = with_session(|s| sanitize_stem(&s.export_stem));
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{stem}_layered.exr"))
        .add_filter("Multi-Layer OpenEXR", &["exr"])
        .save_file()
    else {
        return;
    };
    let res = with_session(|s| {
        if s.gpu_resident_mode && s.pbr_gpu.is_some() {
            let _ = crate::gpu_sync::sync_gpu_readback_to_active_layer(state, s);
        }
        crate::layered_export::export_multilayer_exr(
            &s.stack,
            s.baked_maps.as_ref(),
            &path,
            s.normal_strength,
        )
    });
    match res {
        Ok(()) => state.set_status_message(format!("Exported Multi-Layer EXR to {}", path.display())),
        Err(err) => state.set_status_message(format!("Multi-Layer EXR failed: {err}")),
    }
}

fn trigger_mtlx_export(state: &mut AppState) {
    let stem = with_session(|s| sanitize_stem(&s.export_stem));
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{stem}.mtlx"))
        .add_filter("MaterialX", &["mtlx"])
        .save_file()
    else {
        return;
    };
    let res = with_session(|s| {
        let comp = s.stack.composite_all();
        let px = comp.albedo.get_pixel(comp.albedo.width / 2, comp.albedo.height / 2);
        let r = comp.roughness.get_pixel(comp.roughness.width / 2, comp.roughness.height / 2)[0] as f32 / 255.0;
        let m = comp.metallic.get_pixel(comp.metallic.width / 2, comp.metallic.height / 2)[0] as f32 / 255.0;
        let doc = crate::materialx_io::MaterialXDocument {
            name: stem.clone(),
            base_color: [px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0],
            metallic: m,
            roughness: r,
            emission: if s.emissive_map.is_some() { 1.0 } else { 0.0 },
            albedo_file: Some(format!("{stem}_albedo.png")),
            normal_file: Some(format!("{stem}_normal.png")),
            roughness_file: Some(format!("{stem}_roughness.png")),
            metallic_file: Some(format!("{stem}_metallic.png")),
        };
        crate::materialx_io::export_materialx_mtlx(&doc, &path)
    });
    match res {
        Ok(()) => state.set_status_message(format!("Exported MaterialX to {}", path.display())),
        Err(err) => state.set_status_message(format!("MaterialX export failed: {err}")),
    }
}

fn trigger_mtlx_import(state: &mut AppState) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("MaterialX", &["mtlx"])
        .pick_file()
    else {
        return;
    };
    let ch = state.texture_paint_brush.channel;
    let base_dir = path.parent().unwrap_or_else(|| std::path::Path::new(".")).to_path_buf();
    let res = match crate::materialx_io::import_materialx_mtlx(&path) {
        Ok(doc) => {
            with_session(|s| {
                s.history.record(&s.stack);
                if let Some(layer) = s.stack.active_layer_mut() {
                    s.emissive_map = crate::materialx_io::apply_materialx_to_layer(&doc, &base_dir, layer);
                    s.stack.mark_dirty();
                }
                s.last_live_pbr_revision = 0;
                sync_active_channel_to_viewport(state, s, ch);
                sync_full_pbr_to_viewport(state, s);
            });
            Ok(doc.name)
        }
        Err(e) => Err(e),
    };
    match res {
        Ok(name) => state.set_status_message(format!("Imported MaterialX: {name}")),
        Err(err) => state.set_status_message(format!("MaterialX import failed: {err}")),
    }
}

fn sanitize_stem(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    if cleaned.is_empty() {
        "prop".to_string()
    } else {
        cleaned
    }
}
