//! Illustrator EPS and `.ai` files open from the editing data they carry: layers, groups, names,
//! hidden objects, artboards, colours and images as they were; what the reader doesn't read yet
//! opens as before, with a warning saying why.

use std::io::Write as _;
use std::sync::Arc;

use serde_json::{Value, json};
use vectnor_doc::{Node, NodeKind};
use vectnor_testkit::ai;

use super::*;

fn open(s: &mut Session, name: &str, bytes: &[u8], params: Value) -> Result<Value> {
    let mut p = json!({"name": name, "dataBase64": vectnor_format::base64_encode(bytes)});
    if let (Some(p), Some(extra)) = (p.as_object_mut(), params.as_object()) {
        p.extend(extra.clone());
    }
    s.execute("document.open", &p)
}

/// The `.ai` private data of `data`, compressed as older `.ai` files compress it.
fn compressed(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(data).unwrap();
    [&b"%AI12_CompressedData"[..], &e.finish().unwrap()].concat()
}

fn names(nodes: &[Arc<Node>]) -> Vec<String> {
    nodes.iter().map(|n| n.name.clone().unwrap_or_default()).collect()
}

/// The sample's structure, as [`ai::sample_data`] builds it.
fn check_sample(s: &Session) {
    let doc = &s.doc().unwrap().doc;
    assert_eq!(names(&doc.layers), ["Art", "Hidden"]);
    assert_eq!(doc.artboards.len(), 1);
    assert_eq!(doc.artboards[0].rect, vectnor_geom::Rect::new(0.0, 0.0, 200.0, 100.0));
    let art = doc.layers[0].children().unwrap();
    assert_eq!(names(art), ["Pair", "Ring", "Window"]);
    let pair = art[0].children().unwrap();
    assert_eq!(names(pair), ["Red", ""]);
    assert!(pair[0].visible && !pair[1].visible, "the hidden member stays hidden");
    assert!(matches!(art[1].kind, NodeKind::Compound { .. }));
    assert!(matches!(&art[2].kind, NodeKind::Group { clip: true, children } if matches!(children[0].kind, NodeKind::Path { clipping: true, .. })));
    let hidden = &doc.layers[1];
    assert!(!hidden.visible);
    let kids = hidden.children().unwrap();
    assert_eq!(names(kids), ["Shaded", "", "Sub", ""]);
    assert!(matches!(kids[0].appearance.fill().map(|f| &f.paint), Some(vectnor_color::Paint::Gradient(_))));
    assert_eq!((kids[1].opacity, kids[1].blend), (0.5, vectnor_color::BlendMode::Screen));
    assert!(kids[2].locked && matches!(kids[2].kind, NodeKind::Layer { .. }));
    let NodeKind::Image(im) = &kids[3].kind else { panic!("an image") };
    assert_eq!((im.width, im.height), (2, 1));
}

#[test]
fn an_illustrator_eps_opens_with_its_layers() {
    let mut s = Session::new();
    let r = open(&mut s, "art.eps", &ai::eps(&ai::sample_data(), ai::page_ps()), json!({})).unwrap();
    assert_eq!((&r["format"], &r["warnings"]), (&json!("eps"), &json!([])), "{r}");
    check_sample(&s);
    // Saved as EPS and opened again, it comes back the same.
    let eps = s.execute("document.exportEps", &json!({})).unwrap();
    let bytes = vectnor_format::base64_decode(eps["dataBase64"].as_str().unwrap()).unwrap();
    let r = open(&mut s, "again.eps", &bytes, json!({})).unwrap();
    assert_eq!(r["restored"], json!(true), "{r}");
    check_sample(&s);
}

#[test]
fn an_illustrator_ai_file_opens_from_its_editing_data() {
    let mut s = Session::new();
    let file = ai::ai(&compressed(&ai::sample_data()), ai::page_pdf());
    let r = open(&mut s, "art.ai", &file, json!({})).unwrap();
    assert_eq!(r["format"], json!("ai"), "{r}");
    assert!(r["warnings"].as_array().unwrap().iter().all(|w| !w.as_str().unwrap().contains("weren't read")), "{r}");
    check_sample(&s);
    // Pages picked: the PDF's.
    open(&mut s, "art.ai", &file, json!({"pages": "1"})).unwrap();
    assert_ne!(names(&s.doc().unwrap().doc.layers), ["Art", "Hidden"]);
}

/// Original paths and container, written by the testkit; the PDF draws only the inside path.
fn bounding_fixture(board: [f64; 4]) -> Vec<u8> {
    let rect = |x0, y0, x1, y1| ai::rect(x0 + board[0], y0 + board[1], x1 + board[0], y1 + board[1]);
    let art = format!("0 g\n{}f\n{}f\n", rect(20.0, 28.0, 60.0, 60.0), rect(220.0, 28.0, 245.0, 60.0));
    let crop = format!("%AI3_Cropmarks: {} {} {} {}", board[0], board[1], board[2], board[3]);
    let data = ai::editing_data(200.0, 100.0, &ai::layer("Art", &art))
        .replace("%%BoundingBox: 0 0 200 100", "%%BoundingBox: 20 28 245 60")
        .replace("%%HiResBoundingBox: 0 0 200 100", "%%HiResBoundingBox: 20 28 245 60")
        .replace("%AI3_Cropmarks: 0 0 200 100", &crop);
    ai::ai(&compressed(data.as_bytes()), "0 g 20 28 40 32 re f")
}

#[test]
fn ai_bounding_crop_keeps_editable_pasteboard_art() {
    let file = bounding_fixture([0.0, 0.0, 200.0, 100.0]);
    let mut s = Session::new();
    let crop = vectnor_geom::Rect::new(20.0, 40.0, 60.0, 72.0);
    let art = vectnor_geom::Rect::new(20.0, 40.0, 245.0, 72.0);
    for name in ["pasteboard.ai", "template.ait"] {
        open(&mut s, name, &file, json!({})).unwrap();
        let before = s.doc().unwrap().doc.clone();
        assert_eq!(before.artboards[0].rect, vectnor_geom::Rect::new(0.0, 0.0, 200.0, 100.0));
        assert_eq!(before.art_bounds(), Some(art));
        let r = open(&mut s, name, &file, json!({"cropTo": "bounding"})).unwrap();
        let doc = &s.doc().unwrap().doc;
        assert_eq!(names(&doc.layers), ["Art"], "{name}: {r}");
        assert_eq!(doc.layers, before.layers, "the crop changes the frame, never the editable paths");
        assert_eq!(doc.artboards[0].rect, crop);
        assert_eq!(doc.art_bounds(), Some(art));
        assert!(r["warnings"].as_array().unwrap().iter().all(|w| !w.as_str().unwrap().contains("weren't read")), "{r}");
    }
}

#[test]
fn ai_bounding_crop_translates_into_the_editing_documents_coordinates() {
    let file = bounding_fixture([10.0, 20.0, 210.0, 120.0]);
    let mut s = Session::new();
    open(&mut s, "shift.ai", &file, json!({})).unwrap();
    let before = s.doc().unwrap().doc.clone();
    let r = open(&mut s, "shift.ai", &file, json!({"cropTo": "bounding"})).unwrap();
    let doc = &s.doc().unwrap().doc;
    assert_eq!(names(&doc.layers), ["Art"], "{r}");
    assert_eq!(doc.layers, before.layers);
    let shift = before.artboards[0].rect.origin() - vectnor_geom::Point::ORIGIN;
    assert_eq!(doc.artboards[0].rect, vectnor_geom::Rect::new(20.0, 40.0, 60.0, 72.0) + shift);
}

#[test]
fn ai_bounding_crop_keeps_explicit_page_options_and_stale_fallback() {
    let mut s = Session::new();
    let crop = vectnor_geom::Rect::new(20.0, 40.0, 60.0, 72.0);
    let file = bounding_fixture([0.0, 0.0, 200.0, 100.0]);
    for extra in [json!({"editingData": false}), json!({"layers": false}), json!({"page": 1})] {
        let mut opts = extra;
        opts["cropTo"] = json!("bounding");
        open(&mut s, "page.ai", &file, opts).unwrap();
        let doc = &s.doc().unwrap().doc;
        assert_eq!(names(&doc.layers), ["Page 1"]);
        assert_eq!(doc.artboards[0].rect, crop);
        assert_eq!(doc.art_bounds(), Some(crop));
    }
    for board in [[0.0, 0.0, 180.0, 100.0], [0.0, 0.0, 200.0, 80.0]] {
        let r = open(&mut s, "stale.ai", &bounding_fixture(board), json!({"cropTo": "bounding"})).unwrap();
        let doc = &s.doc().unwrap().doc;
        assert_eq!(names(&doc.layers), ["Page 1"], "{r}");
        assert_eq!(doc.artboards[0].rect, crop);
        assert_eq!(doc.art_bounds(), Some(crop));
        assert!(r["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap().contains("different page")), "{r}");
    }
    // Matching page dimensions never excuse stale artwork or damaged editing bytes.
    let private = vectnor_pdf::illustrator_data(&file, None).unwrap();
    for private in [private, b"%AI12_CompressedData not zlib".to_vec()] {
        let changed = ai::ai(&private, "1 0 0 rg 20 28 40 32 re f");
        let r = open(&mut s, "changed.ai", &changed, json!({"cropTo": "bounding"})).unwrap();
        let doc = &s.doc().unwrap().doc;
        assert_eq!(names(&doc.layers), ["Page 1"], "{r}");
        assert_eq!(doc.artboards[0].rect, crop);
        assert_eq!(doc.art_bounds(), Some(crop));
    }
}

/// A `.ai` file opens with the swatches its palette holds, spot colours the art doesn't use and colour
/// groups included, in place of the default swatches; art painted with Registration (`XZ`) still
/// opens from the editing data.
#[test]
fn an_ai_file_opens_with_the_swatches_of_its_palette() {
    let palette = "%AI5_BeginPalette\n0 0 Pb\n0 0 0 0 1 1 1 Xa\n(White)\nPc\n0.04 0.3 0 0 81.96 21 -8 (Pink ink) 0 2 Xx\n(Pink ink)\nPc\n\
                   0.06 0.98 1 0 (Red ink) 0 x\n(Red ink)\nPc\n1 (Inks) 1 Pg\n0.02 0.1 1 0 (Yellow ink) 0 x\n(Yellow ink)\nPc\nPB\n%AI5_EndPalette\n";
    // The square the page draws, in the red ink, after a stroke colour of Registration.
    let art = format!("0 0 0 0 0 0 0 ([Registration]) 0 1 XZ\n0.06 0.98 1 0 (Red ink) 0 x\n{}f\n", ai::rect(10.0, 50.0, 40.0, 90.0));
    let data = ai::editing_data(200.0, 100.0, &format!("{palette}{}", ai::layer("Art", &art)));
    let mut s = Session::new();
    let r = open(&mut s, "inks.ai", &ai::ai(&compressed(data.as_bytes()), "1 0 0 rg 10 50 30 40 re f"), json!({})).unwrap();
    assert_eq!(r["format"], json!("ai"), "{r}");
    let doc = &s.doc().unwrap().doc;
    assert_eq!(names(&doc.layers), ["Art"], "opened from the editing data: {r}");
    let swatches: Vec<&str> = doc.swatches.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(swatches, ["[None]", "White", "Pink ink", "Red ink"]);
    let pink = doc.swatch("Pink ink").unwrap();
    assert!(pink.spot && pink.global);
    assert_eq!(pink.paint.color(), Some(vectnor_color::Color::lab(81.96, 21.0, -8.0)), "a Lab ink keeps its Lab values");
    let groups: Vec<&str> = doc.swatch_groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(groups, ["Inks"]);
    assert!(doc.swatch("Yellow ink").is_some_and(|s| s.spot), "an ink the art doesn't use");
    let red = &doc.layers[0].children().unwrap()[0];
    assert!(
        matches!(red.appearance.fill().map(|f| &f.paint), Some(vectnor_color::Paint::Solid { swatch: Some(n), .. }) if n == "Red ink"),
        "{:?}",
        red.appearance.fill()
    );
}

#[test]
fn ai_open_does_not_depend_on_the_pdf_drawing_or_its_page_size() {
    let mut s = Session::new();
    let private = compressed(&ai::sample_data());
    // A different drawing on a page with 18 pt extra on each side. The AI document, including
    // its hidden layer, sublayer and named groups, must come from the editing data alone.
    let page = "0 0 1 rg 0 0 236 136 re f";
    let file = ai::ai_with_page_size(&private, page, 236.0, 136.0);
    for name in ["bleed.ai", "template.ait"] {
        let r = open(&mut s, name, &file, json!({})).unwrap();
        assert_eq!(r["warnings"], json!([]), "{name}: {r}");
        check_sample(&s);
    }
    // Explicitly selecting the printed page still opens the PDF-sized drawing.
    for opts in [json!({"editingData": false}), json!({"layers": false}), json!({"page": 1}), json!({"cropTo": "media"})] {
        let r = open(&mut s, "bleed.ai", &file, opts.clone()).unwrap();
        let doc = &s.doc().unwrap().doc;
        assert_eq!(doc.artboards[0].rect, vectnor_geom::Rect::new(0.0, 0.0, 236.0, 136.0), "{opts}: {r}");
        assert_ne!(names(&doc.layers), ["Art", "Hidden"]);
    }
    // A regular PDF keeps the page-first behaviour even if it carries AI editing data.
    open(&mut s, "bleed.pdf", &file, json!({})).unwrap();
    assert_eq!(s.doc().unwrap().doc.artboards[0].rect.width(), 236.0);
}

#[test]
fn a_complete_ai_import_still_protects_the_original_editing_data() {
    let file = ai::ai(&compressed(&ai::sample_data()), ai::page_pdf());
    let mut s = Session::new();
    let original = "/art/complete.ai";
    let r = super::load::open_bytes(&mut s, original, &file, Some(original.into())).unwrap();
    assert_eq!(r["warnings"], json!([]));
    check_sample(&s);
    let st = s.doc().unwrap();
    assert!(st.path.is_none(), "Save must ask for a new name");
    let losses = super::load::overwrite_losses(st, original, &json!({})).unwrap();
    assert!(losses.iter().any(|l| l.contains("original AI editing data")));
    let e = s.execute("document.export", &json!({"path": original, "format": "ai"})).unwrap_err().to_string();
    assert!(e.contains("original AI editing data") && e.contains("acknowledgeLoss"), "{e}");
    assert!(super::load::overwrite_losses(s.doc().unwrap(), "/art/copy.ai", &json!({})).is_none());
    assert!(super::load::overwrite_losses(s.doc().unwrap(), original, &json!({"acknowledgeLoss": true})).is_none());
}

#[test]
fn what_the_reader_doesnt_read_opens_as_before_with_a_warning() {
    let symbols = ai::editing_data(200.0, 100.0, &ai::layer("Art", "/SymbolInstance :\n(Dot) /SymbolRef ,\n;\n"));
    let mut s = Session::new();
    let r = open(&mut s, "symbols.eps", &ai::eps(symbols.as_bytes(), ai::page_ps()), json!({})).unwrap();
    assert!(r["warnings"].to_string().contains("layers weren't read") && r["warnings"].to_string().contains("symbols"), "{r}");
    assert_eq!(names(&s.doc().unwrap().doc.layers), ["Layer 1"]);
    let r = open(&mut s, "symbols.ai", &ai::ai(&compressed(symbols.as_bytes()), ai::page_pdf()), json!({})).unwrap();
    assert!(r["warnings"].to_string().contains("symbols") && r["warnings"].to_string().contains("PDF part"), "{r}");
}

/// A page showing only a placeholder line, as a `.ai` saved without PDF compatibility has.
const PLACEHOLDER: &str = "BT /F1 12 Tf 10 50 Td (Saved without its PDF part) Tj ET";

#[test]
fn an_ai_file_saved_without_its_pdf_part_opens_from_its_editing_data() {
    let mut s = Session::new();
    let r = open(&mut s, "art.ai", &ai::ai(&compressed(&ai::sample_data()), PLACEHOLDER), json!({})).unwrap();
    assert_eq!(r["format"], json!("ai"), "{r}");
    check_sample(&s);
    // Its editing data damaged: it says so (the placeholder isn't the art).
    let e = open(&mut s, "damaged.ai", &ai::ai(b"%AI12_CompressedData not zlib", PLACEHOLDER), json!({})).unwrap_err().to_string();
    assert!(e.contains("without PDF compatibility") && e.contains("zlib"), "{e}");
    // Without editing data, the placeholder still isn't opened as the art.
    let e = open(&mut s, "plain.ai", &ai::ai(b"", PLACEHOLDER), json!({})).unwrap_err().to_string();
    assert!(e.contains("placeholder"), "{e}");
}

#[test]
fn editing_data_false_opens_only_what_the_page_prints() {
    let mut s = Session::new();
    for (name, file) in [("art.eps", ai::eps(&ai::sample_data(), ai::page_ps())), ("art.ai", ai::ai(&compressed(&ai::sample_data()), ai::page_pdf()))]
    {
        let r = open(&mut s, name, &file, json!({"editingData": false})).unwrap();
        let layers = &s.doc().unwrap().doc.layers;
        assert_eq!(layers.len(), 1, "{name}: {r}");
        assert_ne!(names(layers), ["Art"], "{name}: the page's layer");
    }
    let e = open(&mut s, "art.eps", &ai::eps(&ai::sample_data(), ai::page_ps()), json!({"editingData": "no"})).unwrap_err().to_string();
    assert!(e.contains("editingData must be true or false"), "{e}");
    // A file that is only its editing data can't open without it.
    let e = open(&mut s, "art.ai", &ai::ai(&compressed(&ai::sample_data()), PLACEHOLDER), json!({"editingData": false})).unwrap_err().to_string();
    assert!(e.contains("placeholder"), "{e}");
}

#[test]
fn fit_to_artwork_bounds_leaves_out_the_hidden_art_and_guides_the_editing_data_has() {
    // A shown square; a hidden one and a long guide far from it, which the page doesn't draw.
    let art =
        format!("0 g\n{}f\n1 Xw\n{}f\n0 Xw\n-500 20 m\n700 20 L\n(N) *\n", ai::rect(10.0, 10.0, 50.0, 50.0), ai::rect(150.0, 60.0, 190.0, 95.0));
    let data = ai::editing_data(200.0, 100.0, &ai::layer("Art", &art));
    let mut s = Session::new();
    let r = open(&mut s, "fit.eps", &ai::eps(data.as_bytes(), "0 setgray 10 10 40 40 rectfill\n"), json!({})).unwrap();
    let layer = &s.doc().unwrap().doc.layers[0];
    let kids = layer.children().unwrap();
    assert_eq!(kids.len(), 3, "{r}");
    assert!(!kids[1].visible && matches!(kids[2].kind, NodeKind::Path { guide: true, .. }));
    s.execute("artboard.fitToArt", &json!({})).unwrap();
    // The square, 50 to 90 down the 100-point page.
    assert_eq!(s.doc().unwrap().doc.artboards[0].rect, vectnor_geom::Rect::new(10.0, 50.0, 50.0, 90.0));
}

#[test]
fn type_asked_for_as_outlines_opens_a_file_whose_type_shows_from_its_pdf_part() {
    let text = "/AI11Text :\n0 /FreeUndo ,\n0 /FrameIndex ,\n0 /StoryIndex ,\n;\n";
    let data = ai::editing_data(200.0, 100.0, &ai::layer("Art", &format!("0 g\n{}f\n{text}", ai::rect(10.0, 10.0, 50.0, 50.0))));
    let file = ai::ai(&compressed(data.as_bytes()), "0 g 10 10 40 40 re f BT /F1 12 Tf 100 50 Td (Hi) Tj ET");
    let mut s = Session::new();
    // As type, the page's type goes into the text object of the layers.
    let r = open(&mut s, "type.ai", &file, json!({})).unwrap();
    assert_eq!(names(&s.doc().unwrap().doc.layers), ["Art"], "{r}");
    // As outlines, only the PDF part has them.
    let r = open(&mut s, "type.ai", &file, json!({"textAs": "outlines"})).unwrap();
    assert!(r["warnings"].to_string().contains("outlines"), "{r}");
    assert_ne!(names(&s.doc().unwrap().doc.layers), ["Art"], "{r}");
}

/// Original synthetic area type: one frame, or a story linked through two frames.
fn area_text_ai(first_height: f64, second_height: Option<f64>) -> (String, Vec<u8>) {
    fn frame(y: f64, height: f64) -> String {
        let (x0, x1, y0, y1) = (8151.5, 8231.5, 8141.5 + y, 8141.5 + y + height);
        format!(
            "<< /0 << /1 << /0 [ {x0} {y0} {x0} {y0} {x0} {y1} {x0} {y1} {x0} {y1} {x0} {y1} {x1} {y1} {x1} {y1} {x1} {y1} {x1} {y1} {x1} {y0} {x1} {y0} {x1} {y0} {x1} {y0} {x0} {y0} {x0} {y0} ] >> /2 << /0 1 >> >> >>"
        )
    }
    let mut frames = vec![frame(10.0, first_height)];
    let mut objects = "/AI11Text : 0 /StoryIndex , 0 /FrameIndex , ;\n".to_string();
    let mut refs = "<< /0 0 >>".to_string();
    if let Some(height) = second_height {
        frames.push(frame(20.0, height));
        objects.push_str("/AI11Text : 0 /StoryIndex , 1 /FrameIndex , ;\n");
        refs.push_str(" << /0 1 >>");
    }
    let text = format!(
        "/0 << /1 << /0 [ << /0 << /0 << /0 (Helvetica) >> >> >> ] >> /8 << /0 [ {} ] >> >> /1 << /1 [ << /0 << /0 (Sample text) >> /1 << /0 [ {refs} ] >> >> ] /2 << /1 14 >> >>",
        frames.join(" ")
    );
    let mut encoded = String::new();
    for chunk in text.as_bytes().chunks(4) {
        let mut number = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (24 - 8 * i));
        let mut digits = [0u8; 5];
        for d in digits.iter_mut().rev() {
            *d = (number % 85) as u8 + b'!';
            number /= 85;
        }
        encoded.extend(digits.iter().take(chunk.len() + 1).map(|d| char::from(*d)));
    }
    encoded.push_str("~>");
    let body =
        format!("{}%AI11_BeginTextDocument\n/AI11TextDocument : /ASCII85Decode ,\n{encoded}\n%AI11_EndTextDocument\n", ai::layer("Text", &objects));
    let data = ai::editing_data(100.0, 100.0, &body).replace("%%EndComments", "%AI3_TemplateBox: 50 50 50 50\n%%EndComments");
    let file = ai::ai_with_page_size(&compressed(data.as_bytes()), "0 g 0 0 2 2 re f", 100.0, 100.0);
    (data, file)
}

#[test]
fn ai_overflow_warning_is_general_and_keeps_original_text_and_frame() {
    let (data, file) = area_text_ai(4.0, None);
    let expected = vectnor_eps::ai_alone(data.as_bytes()).unwrap().0;
    for name in ["poster.ai", "unrelated.AI", "template.ait"] {
        let loaded = super::load::load(name, &file).unwrap();
        assert!(loaded.warnings.first().is_some_and(|w| w.starts_with("1 imported text frame has overflow text")), "{name}: {:?}", loaded.warnings);
        assert_eq!(loaded.doc.layers, expected.layers, "diagnostic preserves text, styles and geometry");
    }
    let raw = super::load::load("legacy-container.ai", data.as_bytes()).unwrap();
    assert!(raw.warnings.iter().any(|w| w.starts_with("1 imported text frame has overflow text")));
}

#[test]
fn ai_fitting_text_and_flow_into_the_next_linked_frame_do_not_warn() {
    for (first, second) in [(80.0, None), (4.0, Some(80.0))] {
        let (_, file) = area_text_ai(first, second);
        let loaded = super::load::load("different.ai", &file).unwrap();
        assert!(!loaded.warnings.iter().any(|w| w.contains("overflow text")), "{:?}", loaded.warnings);
        if second.is_some() {
            assert_eq!(loaded.doc.text_threads.len(), 1);
        }
    }
    let (_, file) = area_text_ai(4.0, Some(4.0));
    let loaded = super::load::load("linked.ai", &file).unwrap();
    assert!(
        loaded.warnings.iter().any(|w| w.starts_with("1 imported text frame has overflow text")),
        "only the last frame retains overset text: {:?}",
        loaded.warnings
    );
}

/// An incomplete native candidate must not hide the visible page, even though the default AI
/// route first tries editing data independently of its PDF drawing.
#[test]
fn oversized_ai_images_do_not_make_the_native_candidate_look_complete() {
    let raster = "%AI5_BeginRaster\n() 1 XG\n/DeviceGray XN\n[ 1 0 0 1 0 100 ] 6000 6000 0 Xh\n[ 1 0 0 1 0 100 ] 0 0 6000 6000 6000 6000 8 1 0 0 1 0 4 4 0 0\n%%BeginData: 1\rXI\n\0%%EndData\r\nXH\r\n%AI5_EndRaster\r\nN";
    let data = ai::editing_data(200.0, 100.0, &ai::layer("Native image", raster));
    let private = compressed(data.as_bytes());
    let (_, notes) = vectnor_eps::ai_alone(&private).unwrap();
    assert!(notes.iter().any(|w| vectnor_eps::is_loss(w)), "{notes:?}");
    for name in ["oversized.ai", "oversized.AI", "oversized.ait"] {
        let mut s = Session::new();
        let file = ai::ai(&private, "1 0 0 rg 10 10 40 40 re f");
        let result = open(&mut s, name, &file, json!({})).unwrap();
        assert!(result["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap().contains("an image is too large")), "{name}: {result}");
        assert_ne!(names(&s.doc().unwrap().doc.layers), ["Native image"]);
        assert!(s.doc().unwrap().doc.art_bounds().is_some(), "the visible page is retained");
    }
}

#[test]
fn an_ai_file_saved_without_its_pdf_part_opens_with_pages_naming_every_page() {
    let file = ai::ai(&compressed(&ai::sample_data()), PLACEHOLDER);
    for pages in [json!("1"), json!(1), json!("1-")] {
        let mut s = Session::new();
        open(&mut s, "art.ai", &file, json!({"pages": pages})).unwrap();
        check_sample(&s);
    }
    // Without editing data, the placeholder still isn't opened as the art.
    let e = open(&mut Session::new(), "plain.ai", &ai::ai(b"", PLACEHOLDER), json!({"pages": "1"})).unwrap_err().to_string();
    assert!(e.contains("placeholder"), "{e}");
}

fn placeholder_files() -> [String; 3] {
    [compressed(&ai::sample_data()), b"%AI12_CompressedData not zlib".to_vec(), vec![]]
        .map(|private| vectnor_format::base64_encode(&ai::ai(&private, PLACEHOLDER)))
}

#[test]
fn an_ai_file_saved_without_its_pdf_part_pastes_from_its_editing_data() {
    let [sample, damaged, plain] = placeholder_files();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    // clipboard.importPdf (the PDF flavor's command) takes every object of both layers, as
    // document.open reads them.
    let r = s.execute("clipboard.importPdf", &json!({"dataBase64": sample})).unwrap();
    assert_eq!(r["count"], json!(7), "{r}");
    s.execute("edit.paste", &json!({})).unwrap();
    let art = s.doc().unwrap().doc.layers[0].children().unwrap().clone();
    assert_eq!(names(&art), ["Pair", "Ring", "Window", "Shaded", "", "Sub", ""]);
    assert_eq!(art.iter().map(|n| n.visible).collect::<Vec<_>>(), [true, true, true, false, false, false, false], "the hidden layer's objects");
    let e = s.execute("clipboard.importPdf", &json!({"dataBase64": damaged})).unwrap_err().to_string();
    assert!(e.contains("without PDF compatibility") && e.contains("zlib"), "{e}");
    let e = s.execute("clipboard.importPdf", &json!({"dataBase64": plain})).unwrap_err().to_string();
    assert!(e.contains("placeholder"), "{e}");
}

#[test]
fn an_ai_file_saved_without_its_pdf_part_places_from_its_editing_data() {
    let [sample, damaged, plain] = placeholder_files();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    // The place takes the art of the layers that show on the artboard and clips it to the artboard.
    let r = s.execute("file.place", &json!({"name": "art.ai", "dataBase64": sample, "link": false})).unwrap();
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(200.0), Some(100.0)), "{r}");
    let placed = s.doc().unwrap().doc.layers[0].children().unwrap()[0].clone();
    let kids = placed.children().unwrap();
    assert_eq!(names(&kids[1..]), ["Pair", "Ring", "Window"], "after the clipping path");
    // With `crop: "bounding"` the size is the bounds of the art that shows. They run from the red
    // square's left edge to the window's right one; the pair's hidden square, stroked 2 pt wide,
    // is left out.
    let r = s.execute("file.place.info", &json!({"name": "art.ai", "dataBase64": sample, "crop": "bounding"})).unwrap();
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(170.0), Some(40.0)), "{r}");
    // The place takes the art of both layers that show.
    let square = |x: f64| format!("0 g\n{}f\n", ai::rect(x, 10.0, x + 40.0, 50.0));
    let two = ai::editing_data(200.0, 100.0, &[ai::layer("Back", &square(10.0)), ai::layer("Front", &square(110.0))].concat());
    let two = vectnor_format::base64_encode(&ai::ai(&compressed(two.as_bytes()), PLACEHOLDER));
    let r = s.execute("file.place.info", &json!({"name": "two.ai", "dataBase64": two, "crop": "bounding"})).unwrap();
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(140.0), Some(40.0)), "{r}");
    // The file has two 100-point artboards and one placeholder page. The second artboard lies 50
    // below the first. A square of 40 lies on the first and an oblong of 60 × 40 on the second.
    let boards = "%_/Document :\n%_/Dictionary :\n%_/Array :\n\
        %_/Dictionary :\n%_0 100 /RealPointRelToROrigin\n%_ (PositionPoint1) ,\n%_100 0 /RealPointRelToROrigin\n%_ (PositionPoint2) ,\n%_; ,\n\
        %_/Dictionary :\n%_0 -50 /RealPointRelToROrigin\n%_ (PositionPoint1) ,\n%_100 -150 /RealPointRelToROrigin\n%_ (PositionPoint2) ,\n%_; ,\n\
        %_; (ArtboardArray) ,\n%_; /NotRecorded ,\n%_;\n";
    let art = format!("0 g\n{}f\n{}f\n", ai::rect(10.0, 10.0, 50.0, 50.0), ai::rect(10.0, -140.0, 70.0, -100.0));
    let paged = ai::editing_data(100.0, 100.0, &(boards.to_string() + &ai::layer("Art", &art)));
    let paged = vectnor_format::base64_encode(&ai::ai(&compressed(paged.as_bytes()), PLACEHOLDER));
    let mut size = |page: u64| {
        let r = s.execute("file.place.info", &json!({"name": "boards.ai", "dataBase64": paged, "page": page, "crop": "bounding"}));
        r.map(|r| (r["width"].as_f64(), r["height"].as_f64())).map_err(|e| e.to_string())
    };
    assert_eq!(size(1), Ok((Some(40.0), Some(40.0))));
    assert_eq!(size(2), Ok((Some(60.0), Some(40.0))));
    let third = size(3);
    assert!(third.as_ref().is_err_and(|e| e.contains("has 2 page(s)")), "{third:?}");
    let e = s.execute("file.place", &json!({"name": "damaged.ai", "dataBase64": damaged})).unwrap_err().to_string();
    assert!(e.contains("without PDF compatibility") && e.contains("zlib"), "{e}");
    let e = s.execute("file.place", &json!({"name": "plain.ai", "dataBase64": plain})).unwrap_err().to_string();
    assert!(e.contains("placeholder"), "{e}");
}

#[test]
fn ai_placement_fallback_does_not_hide_real_pdf_page_errors_or_change_unsaved_art() {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.rectangle", &json!({"x": 10, "y": 10, "width": 20, "height": 20})).unwrap();
    let before = s.doc().unwrap().doc.clone();
    let real_page = vectnor_format::base64_encode(&ai::ai(&compressed(&ai::sample_data()), ai::page_pdf()));
    let e = s.execute("file.place", &json!({"name": "real.ai", "dataBase64": real_page, "page": 2})).unwrap_err().to_string();
    assert!(e.contains("page 2 does not exist"), "{e}");
    assert_eq!(s.doc().unwrap().doc, before);
    let placeholder = ai::ai(&compressed(&ai::sample_data()), PLACEHOLDER);
    let e = open(&mut s, "placeholder.ai", &placeholder, json!({"pages": "2"})).unwrap_err().to_string();
    assert!(e.contains("page") || e.contains("range"), "{e}");
    assert_eq!(s.doc().unwrap().doc, before);
    let e = s
        .execute("file.place", &json!({"name": "placeholder.ai", "dataBase64": vectnor_format::base64_encode(&placeholder), "crop": "art"}))
        .unwrap_err()
        .to_string();
    assert!(e.contains("only PDF pages"), "{e}");
    assert_eq!(s.doc().unwrap().doc, before);
}

#[test]
fn imported_paragraph_styles_apply_redefine_undo_and_roundtrip_at_source_scale() {
    let mut s = Session::new();
    let doc = vectnor_eps::ai_alone(&ai::paragraph_style_data("శీర్షిక", &[2.0, 2.0], &[Some(19.0), None])).unwrap().0;
    s.add_document(doc, None);
    let ids: Vec<_> = s.doc().unwrap().doc.layers[0].children().unwrap().iter().map(|n| n.id).collect();
    let text = |s: &Session, i: usize| {
        let NodeKind::Text(t) = &s.doc().unwrap().doc.node(ids[i]).unwrap().kind else { panic!("text") };
        (**t).clone()
    };
    let list = s.execute("paraStyle.list", &json!({})).unwrap();
    let def = list["styles"].as_array().unwrap().iter().find(|d| d["name"] == "శీర్షిక").unwrap();
    assert_eq!(def["uses"], json!(2));
    assert_eq!(def["attrs"]["left_indent"], json!(16.0));
    assert_eq!(def["attrs"]["space_before"], json!(6.0));
    assert_eq!(def["attrs"]["tabs"][0]["position"], json!(20.0));
    assert_eq!(text(&s, 0).para.left_indent, 38.0);
    assert_eq!(&text(&s, 1).para.style_attrs(), def["attrs"].as_object().unwrap());
    let initial = text(&s, 1);
    s.execute("paraStyle.apply", &json!({"name": "శీర్షిక", "id": ids[1], "clearOverrides": true})).unwrap();
    assert_eq!(text(&s, 1), initial, "source-scaled definition clears without moving unoverridden type");
    s.execute("text.setFormat", &json!({"ids": [ids[1]], "leftIndent": 24.0})).unwrap();
    s.execute("paraStyle.redefine", &json!({"name": "శీర్షిక", "id": ids[1]})).unwrap();
    assert_eq!(text(&s, 0).para.left_indent, 38.0, "local override survives redefining the imported style");
    assert_eq!(text(&s, 1).para.left_indent, 24.0);
    let before = text(&s, 1);
    s.execute("paraStyle.apply", &json!({"name": "శీర్షిక", "id": ids[1], "clearOverrides": true})).unwrap();
    assert_eq!(text(&s, 1), before, "clearing an unoverridden scaled style does not move text");
    let before = text(&s, 0);
    s.execute("paraStyle.apply", &json!({"name": "శీర్షిక", "id": ids[0], "clearOverrides": true})).unwrap();
    assert_eq!(text(&s, 0).para.left_indent, 24.0);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(text(&s, 0), before);
    s.execute("edit.redo", &json!({})).unwrap();
    let expected = s.doc().unwrap().doc.clone();
    let saved = s.execute("document.serialize", &json!({"format": "vectnor"})).unwrap();
    let mut reopened = Session::new();
    reopened.execute("document.open", &json!({"name": "styles.vcnr", "dataBase64": saved["dataBase64"]})).unwrap();
    assert_eq!(reopened.doc().unwrap().doc.para_styles, expected.para_styles);
    for id in ids {
        assert_eq!(reopened.doc().unwrap().doc.node(id), expected.node(id));
    }
}

#[test]
fn ai_editing_copy_is_extracted_once_across_native_and_page_fallback() {
    let native = ai::ai(&compressed(&ai::sample_data()), ai::page_pdf());
    let art = ai::editing_data(200.0, 100.0, &ai::layer("Unsupported", "/SymbolInstance : (Unknown) /SymbolRef , ;"));
    let fallback = ai::ai(&compressed(art.as_bytes()), "0 g 0 0 10 10 re f");
    let plain = vectnor_testkit::pdf::pdf(&[vectnor_testkit::pdf::PdfPage::new(200.0, 100.0, "0 g 0 0 10 10 re f")], None);
    for source in [&native, &fallback, &plain] {
        super::load::AI_DATA_EXTRACTS.set(0);
        let opened = load("cache.ai", source).unwrap();
        assert_eq!(super::load::AI_DATA_EXTRACTS.get(), 1);
        assert_eq!(opened.doc.artboards.len(), 1);
    }
    super::load::AI_DATA_EXTRACTS.set(0);
    load_with("disabled.ai", &fallback, &LoadOptions { editing_data: false, ..Default::default() }).unwrap();
    assert_eq!(super::load::AI_DATA_EXTRACTS.get(), 0);
}
