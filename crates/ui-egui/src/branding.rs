//! Optional identity for applications embedding SoundCraft's UI.

/// Host-owned identity. Contributor and model credits continue to describe the upstream engine.
#[derive(Clone, Copy, Debug)]
pub struct Branding {
    pub name: &'static str,
    pub icon_png: &'static [u8],
    pub attribution: &'static str,
}

impl Branding {
    pub(crate) fn icon(&self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        let id = egui::Id::unique(("soundcraft-host-icon", self.icon_png.as_ptr(), self.icon_png.len()));
        if let Some(cached) = ctx.data(|data| data.get_temp::<Option<egui::TextureHandle>>(id)) {
            return cached;
        }
        let texture = image::load_from_memory_with_format(self.icon_png, image::ImageFormat::Png).ok().map(|image| {
            let image = image.resize(256, 256, image::imageops::FilterType::Lanczos3).to_rgba8();
            let color = egui::ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], image.as_raw());
            ctx.load_texture("soundcraft-host-icon", color, egui::TextureOptions::LINEAR)
        });
        ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    }

    pub(crate) fn show_icon(&self, ui: &mut egui::Ui, size: f32) {
        if let Some(texture) = self.icon(ui.ctx()) {
            ui.image((texture.id(), egui::vec2(size, size)));
        }
    }
}

impl crate::SoundApp {
    /// Distribution name, independent of session formats and engine command identifiers.
    pub fn display_name(&self) -> &'static str {
        self.services.branding.map_or("SoundCraft", |branding| branding.name)
    }

    pub(crate) fn about_title(&self) -> String {
        crate::localization::text("About SoundCraft").replace("SoundCraft", self.display_name())
    }

    /// Window title for an embedding shell, including the session's unsaved state.
    pub fn window_title(&self) -> String {
        format!("{}{} — {}", self.engine.session().name, if self.engine.is_dirty() { " *" } else { "" }, self.display_name())
    }
}

#[cfg(test)]
mod tests {
    use super::Branding;
    use crate::{Services, SoundApp};
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn host_identity_reaches_menus_about_and_window_title() {
        let _palette = crate::theme::lock_test_palette();
        let mut app = SoundApp::new(soundcraft_engine::Engine::default(), None, Services::default());
        assert_eq!(app.display_name(), "SoundCraft");
        app.services.branding =
            Some(Branding { name: "Sonune", icon_png: b"invalid PNG", attribution: "Based on SoundCraft; original credits retained." });
        app.engine.session_mut().name = "SoundCraft session".into();
        app.engine.execute("track.new", &serde_json::json!({"name": "Voice"})).unwrap();
        assert_eq!(app.window_title(), "SoundCraft session * — Sonune");
        app.ui.show_about = true;
        app.set_system_fonts(false);
        let mut harness =
            Harness::builder().with_context_setup(crate::framework::install_headless).with_size(egui::vec2(1400.0, 900.0)).build_ui_state(
                |ui, app: &mut SoundApp| {
                    app.logic(&ui.ctx().clone());
                    app.ui(ui);
                },
                app,
            );
        harness.run_steps(5);
        assert!(harness.query_by_label("About Sonune").is_some());
        assert!(harness.query_by_label("Based on SoundCraft; original credits retained.").is_some());
        assert!(harness.query_by_label("Contributors").is_some());
        assert!(harness.query_by_label("Models").is_some());
        assert!(harness.query_by_label("About SoundCraft").is_none());
    }

    #[test]
    fn host_icon_cache_is_independent_and_invalid_png_is_safe() {
        fn png(color: [u8; 4]) -> &'static [u8] {
            let mut out = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(2, 2, image::Rgba(color)).write_to(&mut out, image::ImageFormat::Png).unwrap();
            Box::leak(out.into_inner().into_boxed_slice())
        }
        let ctx = egui::Context::default();
        let first = Branding { name: "Host", icon_png: png([0, 128, 255, 255]), attribution: "Credits" };
        let second = Branding { icon_png: png([255, 128, 0, 255]), ..first };
        assert_eq!(first.icon(&ctx).unwrap().id(), first.icon(&ctx).unwrap().id());
        assert_ne!(first.icon(&ctx).unwrap().id(), second.icon(&ctx).unwrap().id());
        assert!(Branding { icon_png: b"invalid PNG", ..first }.icon(&ctx).is_none());
    }
}
