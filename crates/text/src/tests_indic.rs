//! Indic document text stays independent of the English interface; no new font assets.
use super::*;
use kurbo::Point;
use vectnor_doc::{CharStyle, TextRun};

const SAMPLES: &[(&str, &str, &[&str])] = &[
    ("Devanagari", "कि क्ष", &["Noto Sans Devanagari", "Devanagari Sangam MN"]),
    ("Telugu", "కి క్ష", &["Noto Sans Telugu", "Telugu Sangam MN", "Anek Telugu"]),
    ("Bengali", "কি ক্ষ", &["Noto Sans Bengali", "Bangla Sangam MN"]),
    ("Tamil", "கி க்ஷ", &["Noto Sans Tamil", "Tamil Sangam MN"]),
    ("Kannada", "ಕಿ ಕ್ಷ", &["Noto Sans Kannada", "Kannada Sangam MN"]),
    ("Malayalam", "കി ക്ഷ", &["Noto Sans Malayalam", "Malayalam Sangam MN"]),
    ("Gujarati", "કિ ક્ષ", &["Noto Sans Gujarati", "Gujarati Sangam MN"]),
    ("Gurmukhi", "ਕਿ ਕ੍ਰ", &["Noto Sans Gurmukhi", "Gurmukhi Sangam MN"]),
    ("Odia", "କି କ୍ଷ", &["Noto Sans Oriya", "Oriya Sangam MN"]),
];

const FALLBACK_SAMPLES: &[(&str, &[u8; 4], &[u8; 4])] = &[
    ("क्ष", b"dev2", b"deva"),
    ("ক্ষ", b"bng2", b"beng"),
    ("ક્ષ", b"gjr2", b"gujr"),
    ("ਕ੍ਰ", b"gur2", b"guru"),
    ("ಕ್ಷ", b"knd2", b"knda"),
    ("ക്ഷ", b"mlm2", b"mlym"),
    ("କ୍ଷ", b"ory2", b"orya"),
    ("க்ஷ", b"tml2", b"taml"),
    ("క్ష", b"tel2", b"telu"),
    ("ක්ෂ", b"sinh", b"sinh"),
];

#[test]
fn bundled_indic_families_work_without_installed_fonts() {
    let db = FontDb::with_font_dirs(vec![]);
    db.set_system_fallback(false);
    for &(script, sample, families) in SAMPLES {
        let family = families[0];
        if !CRAFT_FONTS.iter().any(|f| f.family == family && f.style == "Regular") {
            continue;
        }
        let face = db.face(family, "Regular").unwrap_or_else(|| panic!("{script}: {family} missing"));
        let style = CharStyle { font_family: family.into(), ..Default::default() };
        let shaped = layout(&db, &TextObject::point(Point::ZERO, sample, style));
        assert!(!shaped.glyphs.is_empty());
        assert!(shaped.glyphs.iter().all(|g| g.font_id == face.id() && g.gid != 0), "{script}: wrong face or missing glyph");
        assert!(shaped.glyphs.iter().any(|g| g.len > 3), "{script}: no joined cluster");
    }
}

/// A cmap is insufficient: generic Unicode faces may have no shaping rules for this script.
#[test]
fn indic_fallback_prefers_script_layout_over_nominal_coverage() {
    for &(sample, modern, legacy) in FALLBACK_SAMPLES {
        for script in [modern, legacy] {
            let db = FontDb::without_craft_fonts(vec![]);
            db.set_system_fallback(false);
            db.add_font(crate::test_fonts::indic_fallback_font("Nominal Coverage", sample, b"latn").unwrap());
            db.add_font(crate::test_fonts::indic_fallback_font("Script Layout", sample, script).unwrap());
            let expected = db.face("Script Layout", "Regular").unwrap();
            let fallback = db.face_covering(sample.chars().next().unwrap()).unwrap();
            assert_eq!(fallback.id(), expected.id(), "UI fallback, {sample}, {script:?}");
            let t = TextObject::point(Point::ZERO, sample, CharStyle::default());
            let l = layout(&db, &t);
            assert!(!l.glyphs.is_empty());
            assert!(l.glyphs.iter().all(|g| g.font_id == expected.id() && g.gid != 0), "canvas fallback: {sample}");
            let explicit =
                layout(&db, &TextObject::point(Point::ZERO, sample, CharStyle { font_family: expected.family.clone(), ..Default::default() }));
            assert_eq!(
                l.glyphs.iter().map(|g| (g.gid, g.advance, g.xf)).collect::<Vec<_>>(),
                explicit.glyphs.iter().map(|g| (g.gid, g.advance, g.xf)).collect::<Vec<_>>()
            );
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn indic_fallback_searches_installed_layout_before_loaded_nominal_coverage() {
    let dir = std::env::temp_dir().join(format!("vectnor-indic-fallback-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("scripted.ttf");
    std::fs::write(&path, crate::test_fonts::indic_fallback_font("Installed Telugu Layout", "క్ష", b"tel2").unwrap()).unwrap();
    let db = FontDb::without_craft_fonts(vec![dir.clone()]);
    db.add_font(crate::test_fonts::indic_fallback_font("Loaded Nominal Coverage", "క్ష", b"latn").unwrap());
    let chosen = db.face_covering('క').unwrap();
    assert_eq!(chosen.family, "Installed Telugu Layout");
    assert!(layout(&db, &TextObject::point(Point::ZERO, "క్ష", CharStyle::default())).glyphs.iter().all(|g| g.font_id == chosen.id()));
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn indic_fallback_keeps_last_resort_and_explicit_font_choice() {
    let db = FontDb::without_craft_fonts(vec![]);
    db.set_system_fallback(false);
    db.add_font(crate::test_fonts::indic_fallback_font("Nominal Only", "క్ష", b"latn").unwrap());
    let nominal = db.face("Nominal Only", "Regular").unwrap();
    assert_eq!(db.face_covering('క').unwrap().id(), nominal.id(), "keep visible text when no shaping font exists");
    db.add_font(crate::test_fonts::indic_fallback_font("Shaped Telugu", "క్ష", b"tel2").unwrap());
    let t = TextObject::point(Point::ZERO, "క్ష", CharStyle { font_family: nominal.family.clone(), ..Default::default() });
    assert!(layout(&db, &t).glyphs.iter().all(|g| g.font_id == nominal.id()), "an explicit covering face is the user's choice");
    assert_eq!(db.face_covering('A').unwrap().family, FALLBACK_FAMILY, "Latin fallback unchanged");
}

#[test]
fn indic_shaping_keeps_marks_clusters_and_equal_style_run_splits() {
    let db = FontDb::global();
    for (script, source, candidates) in SAMPLES {
        let face = candidates
            .iter()
            .filter_map(|name| db.face(name, "Regular"))
            .find(|face| source.chars().filter(|c| !c.is_whitespace()).all(|c| face.covers(c)));
        let Some(face) = face else {
            eprintln!("SKIPPED: {script} shaping; install a suitable font or supply CRAFT_FONTS_DIR");
            continue;
        };
        eprintln!("ASSERTIONS RUN: {script} shaping with {}", face.family);
        let st = CharStyle { font_family: face.family.clone(), font_style: face.style.clone(), size: 32.0, ..Default::default() };
        let t = TextObject::point(Point::ZERO, source, st.clone());
        let whole = layout(db, &t);
        assert!(!whole.glyphs.is_empty(), "{script}");
        assert!(whole.glyphs.iter().all(|g| g.gid != 0), "{script}: missing glyph");
        assert!(whole.glyphs.iter().any(|g| !g.outline.elements().is_empty()), "{script}: missing outlines");
        let clusters: std::collections::BTreeSet<_> = whole.glyphs.iter().map(|g| (g.byte, g.len)).collect();
        assert_eq!(clusters.iter().map(|(_, len)| len).sum::<usize>(), source.len(), "{script}: every source byte retained");
        assert!(clusters.iter().all(|(byte, len)| source.get(*byte..byte + len).is_some()), "{script}: valid UTF-8 clusters");
        assert!(
            clusters.iter().any(|(byte, len)| source.get(*byte..byte + len).is_some_and(|s| s.chars().count() > 1)),
            "{script}: a matra/conjunct stays with its base"
        );
        let mut split = t.clone();
        split.runs = source.chars().map(|c| TextRun::new(c.to_string(), st.clone())).collect();
        let split_layout = layout(db, &split);
        assert_eq!(split.plain_text(), *source);
        assert_eq!(whole.glyphs.len(), split_layout.glyphs.len(), "{script}: equal-style split must not break shaping");
        for (a, b) in whole.glyphs.iter().zip(&split_layout.glyphs) {
            assert_eq!((a.gid, a.byte, a.len, a.advance, a.origin), (b.gid, b.byte, b.len, b.advance, b.origin), "{script}");
        }
    }
}

#[test]
fn indic_graphemes_keep_raw_subclusters_together_for_spacing_and_wrap() {
    use crate::test_fonts::{HALF_FORM_FAMILY, half_form_font};
    use vectnor_geom::{Rect, shapes};
    let db = FontDb::with_font_dirs(vec![]);
    db.add_font(half_form_font(true).unwrap());
    let st = CharStyle { font_family: HALF_FORM_FAMILY.into(), size: 32.0, h_scale: 200.0, ..Default::default() };
    let plain = "क्षक्ष";
    let t = TextObject::point(Point::ZERO, plain, st);
    let normal = layout(&db, &t);
    assert!(normal.glyphs.len() >= 4, "half forms and base consonants remain distinct glyphs");
    assert!(
        normal.glyphs.iter().all(|g| g.byte % 9 == 0 && g.len == 9),
        "each glyph maps to its complete editing syllable: {:?}",
        normal.glyphs.iter().map(|g| (g.byte, g.len)).collect::<Vec<_>>()
    );
    let mut spaced = t.clone();
    spaced.runs[0].style.tracking = 100.0;
    let tracked = layout(&db, &spaced);
    let width = |l: &TextLayout| l.glyphs.iter().map(|g| g.advance).sum::<f64>();
    assert!((width(&tracked) - width(&normal) - 6.4).abs() < 1e-6, "tracking is added once per syllable, not between half and base forms");
    let mut wrapped = t.clone();
    wrapped.kind = vectnor_doc::TextKind::Area { frame: shapes::rectangle(Rect::new(0.0, 0.0, normal.lines[0].ascent + 1.0, 500.0)) };
    let l = layout(&db, &wrapped);
    assert_eq!(l.lines.iter().map(|l| (l.start, l.end)).collect::<Vec<_>>(), vec![(0, 9), (9, 18)], "a narrow frame must never split the conjunct");
    for line in &l.lines {
        assert!(l.glyphs[line.glyph_start..line.glyph_end].iter().all(|g| g.byte == line.start));
    }
}
