use super::*;
use vectnor_geom::BezPath;
use vectnor_text::{FileFontInfo, FileGlyph, FontDb, build_file_font};

fn font(family: &str, ascent: f64, descent: f64, visible: bool) -> Vec<u8> {
    let glyphs = "Sample"
        .chars()
        .map(|ch| {
            let mut outline = BezPath::new();
            if visible {
                outline.move_to((50.0, 0.0));
                outline.line_to((50.0, 700.0));
                outline.line_to((450.0, 700.0));
                outline.line_to((450.0, 0.0));
                outline.close_path();
            }
            FileGlyph { ch, outline, advance: 500.0 }
        })
        .collect::<Vec<_>>();
    build_file_font(
        &FileFontInfo { family: family.into(), style: "Regular".into(), ascent, descent, fs_type: Some(0), ..Default::default() },
        &glyphs,
    )
    .unwrap()
}

fn ink_y(image: &egui::ColorImage) -> Option<(usize, usize)> {
    let mut rows = image.pixels.iter().enumerate().filter(|(_, p)| p.a() > 0).map(|(i, _)| i / image.size[0]);
    let first = rows.next()?;
    Some((first, rows.next_back().unwrap_or(first)))
}

#[test]
fn visible_sample_ink_is_centered_despite_extreme_face_metrics() {
    let db = FontDb::with_font_dirs(vec![]);
    for (file, family, asc, desc) in [
        ("deep-descent.ttf", "Vectnor Sample Deep Descent", 800.0, -3200.0),
        ("tall-ascent.ttf", "Vectnor Sample Tall Ascent", 3200.0, -800.0),
        ("normal.ttf", "Vectnor Sample Normal", 800.0, -200.0),
    ] {
        let bytes = font(family, asc, desc, true);
        // Optional original synthetic font programs for local native-app verification.
        if let Some(dir) = std::env::var_os("VECTNOR_SAMPLE_ARTIFACT_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(file), &bytes).unwrap();
        }
        assert_eq!(db.add_font(bytes), 1);
        for px in [24, 48, 96] {
            let image = render_sample_from(&db, family, "Regular", "Sample", px).unwrap();
            assert_eq!(image.size[1], px as usize);
            let (top, bottom) = ink_y(&image).unwrap();
            let center = (top + bottom + 1) as f64 / 2.0;
            assert!((center - f64::from(px) / 2.0).abs() <= 1.0, "{family} at {px}px: ink rows {top}..={bottom}");
        }
    }
}

#[test]
fn samples_without_visible_ink_keep_a_bounded_blank_mask() {
    let family = "Vectnor Sample Empty";
    let db = FontDb::with_font_dirs(vec![]);
    assert_eq!(db.add_font(font(family, 800.0, -3200.0, false)), 1);
    let image = render_sample_from(&db, family, "Regular", "Sample", 24).unwrap();
    assert_eq!(image.size[1], 24);
    assert!(image.size[0] > 0 && image.size[0] <= 240);
    assert!(ink_y(&image).is_none());
    assert!(render_sample_from(&db, family, "Regular", "Sample", 0).is_none());
    assert!(render_sample_from(&db, family, "Regular", "Sample", 97).is_none());
}

#[test]
fn row_clip_preserves_sample_scale_and_uvs_on_panel_and_paper() {
    for tint in [Color32::WHITE, Color32::BLACK] {
        let ctx = egui::Context::default();
        let tex = ctx.load_texture("sample-row-clip-test", egui::ColorImage::filled([80, 48], Color32::WHITE), Default::default());
        let area = egui::Rect::from_min_size(egui::pos2(20.0, 80.0), vec2(30.0, 24.0));
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(200.0, 200.0))), ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| paint_sample(ui, area, &tex, tint));
        output.textures_delta.clear();
        let (clip, mesh) = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Mesh(m) if m.texture_id == tex.id() => Some((s.clip_rect, m)),
                _ => None,
            })
            .unwrap();
        assert_eq!(clip, area);
        let positions = egui::Rect::from_points(&mesh.vertices.iter().map(|v| v.pos).collect::<Vec<_>>());
        assert!(mesh.vertices.iter().all(|v| v.color == tint));
        let uvs = egui::Rect::from_points(&mesh.vertices.iter().map(|v| v.uv).collect::<Vec<_>>());
        // Correct cropping may use a complete quad or a cropped quad with matching UVs.
        // In either case one texture pixel must keep the same physical scale on both axes.
        let scale = vec2(positions.width() / uvs.width(), positions.height() / uvs.height());
        assert!((scale.x - 80.0).abs() < 0.001 && (scale.y - 48.0).abs() < 0.001, "sample scale: {scale:?}");
        let middle = positions.top() + (0.5 - uvs.top()) * scale.y;
        assert!((middle - area.center().y).abs() < 0.001);
        assert!((positions.left() - uvs.left() * scale.x - area.left()).abs() < 0.001);
    }
}
