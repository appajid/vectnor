//! Embedded-font import, editing, resources and native/clipboard lifecycle, using original
//! synthetic fonts and ISO 32000-1 composite-font dictionaries. No external font installation.
use crate::Session;
use serde_json::{Value, json};
use std::sync::Arc;
use vectnor_doc::{Document, FILE_FONT_MIME, NodeId, NodeKind, TextObject};
use vectnor_geom::{Rect, Shape};
use vectnor_testkit::pdf::{PdfPage, first_extra, pdf_with};
use vectnor_text::{FileFontInfo, FileGlyph, FontDb, build_file_font};

const FAMILY: &str = "Vectnor Embedded Test";
fn stream(dict: &str, data: &str) -> String {
    format!("<< {dict} /Length {} >>\nstream\n{data}\nendstream", data.len())
}
fn program(fs_type: u16) -> Vec<u8> {
    let glyphs: Vec<_> = "Alpha betaOther tx"
        .chars()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|ch| {
            let w = 250.0 + f64::from(ch as u32 % 7) * 30.0;
            FileGlyph { ch, outline: if ch == ' ' { Default::default() } else { Rect::new(15.0, 0.0, w, 700.0).to_path(0.1) }, advance: w + 80.0 }
        })
        .collect();
    build_file_font(
        &FileFontInfo {
            family: FAMILY.into(),
            style: "Regular".into(),
            postscript: "VectnorEmbeddedTest-Regular".into(),
            ascent: 800.0,
            descent: -200.0,
            fs_type: Some(fs_type),
        },
        &glyphs,
    )
    .unwrap()
}
fn fixture(fs_type: u16) -> Vec<u8> {
    let font = program(fs_type);
    let db = FontDb::with_font_dirs(vec![]);
    db.add_font(font.clone());
    let face = db.face(FAMILY, "Regular").unwrap();
    let n = first_extra(1);
    let chars: std::collections::BTreeSet<char> = "Alpha betaOther tx".chars().collect();
    let mapping: Vec<_> = chars.iter().map(|&c| format!("<{:04X}> <{:04X}>", face.glyph_for(c), c as u32)).collect();
    let widths: Vec<_> =
        chars.iter().map(|&c| format!("{} [{}]", face.glyph_for(c), face.advance(face.glyph_for(c)) * 1000.0 / face.units_per_em())).collect();
    let cmap = format!(
        "/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def /CMapName /Vectnor-Test def /CMapType 2 def 1 begincodespacerange <0000> <FFFF> endcodespacerange {} beginbfchar\n{}\nendbfchar endcmap CMapName currentdict /CMap defineresource pop end end",
        mapping.len(),
        mapping.join("\n")
    );
    let hex = font.iter().map(|b| format!("{b:02X}")).collect::<String>() + ">";
    let objects = [
        stream(&format!("/Length1 {} /Filter /ASCIIHexDecode", font.len()), &hex),
        format!(
            "<< /Type /FontDescriptor /FontName /VectnorEmbeddedTest-Regular /Flags 4 /FontBBox [0 -200 1000 1000] /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 80 /FontFile2 {n} 0 R >>"
        ),
        format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /VectnorEmbeddedTest-Regular /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {} 0 R /CIDToGIDMap /Identity /DW 1000 /W [{}] >>",
            n + 1,
            widths.join(" ")
        ),
        stream("", &cmap),
    ];
    let refs: Vec<&str> = objects.iter().map(String::as_str).collect();
    let resources = format!(
        "/Font << /F1 << /Type /Font /Subtype /Type0 /BaseFont /VectnorEmbeddedTest-Regular /Encoding /Identity-H /DescendantFonts [{} 0 R] /ToUnicode {} 0 R >> >>",
        n + 2,
        n + 3
    );
    let shown = |text: &str| text.chars().map(|c| format!("{:04X}", face.glyph_for(c))).collect::<String>();
    let content = format!("BT /F1 20 Tf 1 0 0 1 20 110 Tm <{}> Tj /F1 16 Tf 1 0 0 1 20 60 Tm <{}> Tj ET", shown("Alpha beta"), shown("Other text"));
    pdf_with(&[PdfPage { resources, ..PdfPage::new(300.0, 160.0, &content) }], &refs, None)
}
fn open(s: &mut Session, bytes: &[u8], name: &str, extra: Value) -> Value {
    let mut p = json!({"name":name,"dataBase64":vectnor_format::base64_encode(bytes)});
    p.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    s.execute("document.open", &p).unwrap()
}
fn texts(d: &Document) -> Vec<(NodeId, TextObject)> {
    let mut v = vec![];
    d.walk(|n| {
        if let NodeKind::Text(t) = &n.kind {
            v.push((n.id, (**t).clone()));
        }
    });
    v
}
fn carried(t: &TextObject) -> bool {
    let db = FontDb::global();
    let l = vectnor_text::layout(db, t);
    !l.glyphs.is_empty() && l.glyphs.iter().all(|g| db.is_file_font(g.font_id))
}
fn serialized(s: &mut Session, format: &str) -> (Vec<u8>, Value) {
    let value = s.execute("document.serialize", &json!({"format":format,"background":"white","advanced":{"outlineText":false}})).unwrap();
    let bytes = match value["text"].as_str() {
        Some(text) => text.as_bytes().to_vec(),
        None => vectnor_format::base64_decode(value["dataBase64"].as_str().unwrap()).unwrap(),
    };
    (bytes, value)
}
#[test]
fn embedded_font_stays_live_through_native_reopen_edit_and_undo() {
    let mut s = Session::new();
    let opened = open(&mut s, &fixture(0), "embedded.pdf", json!({}));
    assert!(opened["warnings"].to_string().contains("embedded glyphs until its text is edited"));
    let objects = texts(&s.active().unwrap().doc);
    assert_eq!(objects.len(), 2);
    assert!(objects.iter().all(|(_, t)| carried(t)));
    let (before, warning) = serialized(&mut s, "png");
    assert!(!warning["warnings"].to_string().contains("written in the fallback"));
    let fonts = s.execute("text.fonts", &json!({})).unwrap();
    assert_eq!(fonts[0]["missing"], true);
    assert_eq!(fonts[0]["carriedRuns"], fonts[0]["runs"]);
    assert_eq!(fonts[0]["missingGlyphs"], 0);
    let missing = s.execute("text.missingFonts", &json!({})).unwrap();
    assert_eq!(missing["fonts"][0]["carriedRuns"], fonts[0]["carriedRuns"]);
    assert_eq!(missing["fonts"][0]["runs"], fonts[0]["runs"]);
    let (native, _) = serialized(&mut s, "vectnor");
    let raw = vectnor_format::load(&native).unwrap();
    assert!(raw.images.values().any(|b| b.mime == FILE_FONT_MIME));
    open(&mut s, &native, "reopened.vcnr", json!({}));
    assert_eq!(serialized(&mut s, "png").0, before);
    let id = texts(&s.active().unwrap().doc)[0].0;
    s.execute("text.editRange", &json!({"id":id.0,"start":0,"end":1,"insert":"Z"})).unwrap();
    let objects = texts(&s.active().unwrap().doc);
    assert!(!carried(&objects[0].1));
    assert!(carried(&objects[1].1));
    assert!(serialized(&mut s, "png").1["warnings"].to_string().contains("written in the fallback"));
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(serialized(&mut s, "png").0, before);
    assert!(texts(&s.active().unwrap().doc).iter().all(|(_, t)| carried(t)));
    s.execute("edit.redo", &json!({})).unwrap();
    assert!(!carried(&texts(&s.active().unwrap().doc)[0].1));
}
#[test]
fn clipboard_owns_carried_fonts_after_source_closes_and_relinks_conflicting_keys() {
    let mut s = Session::new();
    open(&mut s, &fixture(0), "source.pdf", json!({}));
    let source = texts(&s.active().unwrap().doc)[0].clone();
    let key = source.1.file_fonts.as_ref().unwrap().fonts[0].key.clone();
    s.execute("select.set", &json!({"ids":[source.0.0]})).unwrap();
    s.execute("edit.copy", &json!({})).unwrap();
    s.close_document(0);
    s.execute("file.new", &json!({"width":300,"height":160})).unwrap();
    s.edit("key conflict", |d, _| {
        d.images.insert(key.clone(), vectnor_doc::ImageBlob::new(FILE_FONT_MIME, b"different font".to_vec()));
        Ok(())
    })
    .unwrap();
    s.execute("edit.pasteInPlace", &json!({})).unwrap();
    let copied = texts(&s.active().unwrap().doc);
    assert_eq!(copied.len(), 1);
    assert!(carried(&copied[0].1));
    assert_ne!(copied[0].1.file_fonts.as_ref().unwrap().fonts[0].key, key);
    let (native, _) = serialized(&mut s, "vectnor");
    open(&mut s, &native, "pasted.vcnr", json!({}));
    assert!(carried(&texts(&s.active().unwrap().doc)[0].1));
}
#[test]
fn embedded_font_option_preference_and_strict_validation() {
    let bytes = fixture(0);
    let mut s = Session::new();
    assert!(s.prefs.use_embedded_fonts);
    s.execute("prefs.set", &json!({"key":"useEmbeddedFonts","value":false})).unwrap();
    open(&mut s, &bytes, "off.pdf", json!({}));
    assert!(texts(&s.active().unwrap().doc).iter().all(|(_, t)| t.file_fonts.is_none()));
    open(&mut s, &bytes, "override.pdf", json!({"embeddedFonts":true}));
    assert!(texts(&s.active().unwrap().doc).iter().all(|(_, t)| carried(t)));
    assert!(s.execute("document.open", &json!({"name":"bad.pdf","dataBase64":vectnor_format::base64_encode(&bytes),"embeddedFonts":"yes"})).is_err());
}
#[test]
fn missing_invalid_native_resources_warn_and_cannot_borrow_another_documents_font() {
    let mut s = Session::new();
    open(&mut s, &fixture(0), "source.pdf", json!({}));
    let (native, _) = serialized(&mut s, "vectnor");
    let mut changed = vectnor_format::load(&native).unwrap();
    for b in changed.images.values_mut() {
        if b.mime == FILE_FONT_MIME {
            b.bytes = Arc::new(b"invalid font".to_vec());
        }
    }
    let bad = vectnor_format::save(&changed, false);
    let report = open(&mut s, &bad, "bad.vcnr", json!({}));
    assert!(report["warnings"].to_string().contains("could not be used"));
    assert!(texts(&s.active().unwrap().doc).iter().all(|(_, t)| !carried(t)));
    open(&mut s, &native, "good.vcnr", json!({}));
    assert!(texts(&s.active().unwrap().doc).iter().all(|(_, t)| carried(t)));
}
#[test]
fn embedding_flags_and_svg_pdf_exports_use_the_carried_program() {
    let mut s = Session::new();
    open(&mut s, &fixture(2), "restricted.pdf", json!({}));
    for (_, t) in texts(&s.active().unwrap().doc) {
        let f = FontDb::global().file_faces(&t);
        assert_eq!(f[0].as_ref().unwrap().fs_type(), 2);
    }
    let detail = s.execute("document.info", &json!({"category":"fontDetails"})).unwrap().to_string();
    assert!(detail.contains("embedding not allowed"), "{detail}");
    let (_, out) = serialized(&mut s, "pdf");
    assert!(out["warnings"].to_string().contains("embedding"));
    let (svg, warnings) = serialized(&mut s, "svg");
    let svg = String::from_utf8(svg).unwrap();
    assert!(!svg.contains("<text"));
    assert!(warnings["warnings"].to_string().contains("carried font"));
    let mut s = Session::new();
    open(&mut s, &fixture(0), "allowed.pdf", json!({}));
    let (pdf, meta) = serialized(&mut s, "pdf");
    assert!(String::from_utf8_lossy(&pdf).contains("/FontFile2"));
    assert!(!meta["warnings"].to_string().contains("fallback font"));
}

#[test]
fn placed_native_art_and_embedded_svg_keep_their_font_resources() {
    let mut s = Session::new();
    open(&mut s, &fixture(0), "source.pdf", json!({}));
    let (native, _) = serialized(&mut s, "vectnor");
    s.close_document(0);
    s.execute("file.new", &json!({"width":300,"height":160})).unwrap();
    s.execute("file.place", &json!({"name":"source.vcnr","dataBase64":vectnor_format::base64_encode(&native),"link":false})).unwrap();
    let placed = texts(&s.active().unwrap().doc);
    assert_eq!(placed.len(), 2);
    assert!(placed.iter().all(|(_, t)| carried(t)));
    let svg = s.execute("document.serialize", &json!({"format":"svg","embedFonts":true})).unwrap();
    let svg = svg["text"].as_str().unwrap();
    assert!(svg.contains("<text"), "embedding permitted: live SVG text");
    assert!(svg.contains("@font-face") && svg.contains("base64,"), "self-contained font program");
    let (reopen, _) = serialized(&mut s, "vectnor");
    open(&mut s, &reopen, "placed.vcnr", json!({}));
    assert!(texts(&s.active().unwrap().doc).iter().all(|(_, t)| carried(t)));
}
