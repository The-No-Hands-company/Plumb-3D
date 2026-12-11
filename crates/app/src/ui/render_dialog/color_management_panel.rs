use crate::state::AppState;
use egui::Ui;
use render_pathtracer::{ColorLook, ViewTransform};

pub fn draw_color_management_section(state: &mut AppState, ui: &mut Ui) {
    egui::CollapsingHeader::new("Color Management")
        .default_open(false)
        .show(ui, |ui| {
            let cm = &mut state.color_management;

            egui::ComboBox::from_label("View Transform")
                .selected_text(view_transform_label(cm.view_transform))
                .show_ui(ui, |ui| {
                    for vt in ALL_VIEW_TRANSFORMS {
                        ui.selectable_value(&mut cm.view_transform, *vt, view_transform_label(*vt));
                    }
                });

            egui::ComboBox::from_label("Look")
                .selected_text(look_label(cm.look))
                .show_ui(ui, |ui| {
                    for l in ALL_LOOKS {
                        ui.selectable_value(&mut cm.look, *l, look_label(*l));
                    }
                });

            ui.add(egui::Slider::new(&mut cm.exposure, -6.0..=6.0).text("Exposure EV"));
            ui.add(egui::Slider::new(&mut cm.gamma, 0.1..=4.0).text("Gamma").logarithmic(true));
            ui.separator();
            ui.label(egui::RichText::new("Display Device").weak());
            ui.text_edit_singleline(&mut cm.display_device);
            ui.checkbox(&mut cm.apply_to_viewport, "Apply to Viewport");
        });
}

fn view_transform_label(vt: ViewTransform) -> &'static str {
    match vt {
        ViewTransform::Raw => "Raw",
        ViewTransform::Standard => "Standard",
        ViewTransform::Filmic => "Filmic",
        ViewTransform::AgX => "AgX",
        ViewTransform::Aces => "ACES",
        ViewTransform::FalseColor => "False Color",
    }
}

fn look_label(l: ColorLook) -> &'static str {
    match l {
        ColorLook::None => "None",
        ColorLook::LowContrast => "Low Contrast",
        ColorLook::MediumLowContrast => "Medium Low Contrast",
        ColorLook::MediumHighContrast => "Medium High Contrast",
        ColorLook::HighContrast => "High Contrast",
        ColorLook::VeryHighContrast => "Very High Contrast",
    }
}

const ALL_VIEW_TRANSFORMS: &[ViewTransform] = &[
    ViewTransform::Filmic,
    ViewTransform::AgX,
    ViewTransform::Aces,
    ViewTransform::Standard,
    ViewTransform::Raw,
    ViewTransform::FalseColor,
];

const ALL_LOOKS: &[ColorLook] = &[
    ColorLook::None,
    ColorLook::LowContrast,
    ColorLook::MediumLowContrast,
    ColorLook::MediumHighContrast,
    ColorLook::HighContrast,
    ColorLook::VeryHighContrast,
];
