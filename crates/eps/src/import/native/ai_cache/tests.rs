use super::*;
use crate::import::tests_native::{layer, native_with_text, text_document, text_object, unsplit_document};
use vectnor_doc::{CharStyle, TextObject};

struct Fresh(bool);
impl Drop for Fresh {
    fn drop(&mut self) {
        READ_AFRESH.set(self.0);
    }
}

fn measured<T>(fresh: bool, f: impl FnOnce() -> T) -> (T, (u64, u64, u64)) {
    let _guard = Fresh(READ_AFRESH.replace(fresh));
    crate::import::ate::TEXTS_READS.set(0);
    STRUCTURE_READS.set(0);
    PRIVATE_DECODES.set(0);
    let result = f();
    (result, (crate::import::ate::TEXTS_READS.get(), STRUCTURE_READS.get(), PRIVATE_DECODES.get()))
}

fn data(text: &str, suffix: &str) -> Vec<u8> {
    let document = text_document(&[(text, 0, (8201.5, 8171.5), (0.0, 0.0), 0.0)]);
    let bytes = std::iter::once(0xfeu8).chain(std::iter::once(0xff)).chain(text.encode_utf16().flat_map(u16::to_be_bytes));
    let literal = format!("({})", bytes.map(|b| format!("\\{b:03o}")).collect::<String>());
    let document = document.replacen(&format!("({text})"), &literal, 1);
    native_with_text(&layer("Text", true, &(text_object(0) + suffix)), &unsplit_document(&document)).into_bytes()
}

fn visible(text: &str, xf: Affine) -> Document {
    let mut doc = Document::new(100.0, 100.0);
    let mut t = TextObject::point(Point::ZERO, text, CharStyle::default());
    t.xf = xf;
    let id = doc.alloc_id();
    Arc::make_mut(&mut doc.layers[0]).children_mut().unwrap().push(Arc::new(Node::new(id, NodeKind::Text(Box::new(t)))));
    doc
}

#[test]
fn native_attempt_and_page_build_share_text_and_match_fresh_reads() {
    let source = data("First story", "");
    let open = || {
        let mut layers = AiLayers::new(&source);
        let first = layers.alone().unwrap();
        assert!(first.1.is_empty(), "{:?}", first.1);
        let page = first.0.clone();
        (first, layers.layered(page, vec!["page note".into()], false))
    };
    let (cached, counts) = measured(false, open);
    assert_eq!(counts, (1, 2, 1));
    let (fresh, counts) = measured(true, open);
    assert_eq!(counts, (2, 2, 1));
    assert_eq!(cached, fresh);
}

#[test]
fn absent_and_corrupt_text_are_cached_through_build_and_recovery() {
    let valid = data("Unread story", "");
    let marker = b"%AI11_BeginTextDocument";
    let at = valid.windows(marker.len()).position(|w| w == marker).unwrap();
    for tail in [b"".as_slice(), b"%AI11_BeginTextDocument\n/AI11TextDocument : /ASCII85Decode ,\nbad!~>\n%AI11_EndTextDocument\n"] {
        let source = [&valid[..at], tail].concat();
        let open = || {
            let mut layers = AiLayers::new(&source);
            let first = layers.alone().unwrap();
            assert!(first.1.iter().any(|w| w.ends_with(TYPE_LEFT_OUT)));
            (first, layers.layered(visible("Page text", Affine::translate((10.0, 20.0))), vec![], false))
        };
        let (cached, counts) = measured(false, open);
        assert_eq!(counts.0, 1);
        let (fresh, counts) = measured(true, open);
        assert!(counts.0 >= 2, "the control must really re-read the failed text");
        assert_eq!(cached, fresh);
    }
}

#[test]
fn failed_structure_is_cached_without_bypassing_original_frame_recovery() {
    let source = data("Hello world", "/SymbolInstance : (Unsupported) /SymbolRef , ;\n");
    let structure = ai::read_for_text(&source).unwrap();
    let (native, _) = build_structure(&source, structure, None, Page::Artboard, false, &mut ReadText::default()).unwrap();
    let mut originals = vec![];
    native.walk(|n| {
        if let NodeKind::Text(t) = &n.kind {
            originals.push((**t).clone());
        }
    });
    let original = originals.first().unwrap();
    let mut page = visible("Hello ", original.xf);
    let mut second = visible("world", Affine::translate((25.0, 0.0)) * original.xf);
    let mut node = Arc::make_mut(&mut second.layers[0]).children_mut().unwrap().remove(0);
    Arc::make_mut(&mut node).id = page.alloc_id();
    Arc::make_mut(&mut page.layers[0]).children_mut().unwrap().push(node);
    let open = || {
        let mut layers = AiLayers::new(&source);
        assert!(layers.alone().is_err());
        layers.layered(page.clone(), vec!["page note".into()], false)
    };
    let (cached, counts) = measured(false, open);
    assert_eq!(counts, (1, 1, 1));
    assert!(cached.1.iter().any(|w| w.contains("1 original text frames restored")), "{:?}", cached.1);
    let (fresh, counts) = measured(true, open);
    assert_eq!(counts, (1, 2, 1));
    assert_eq!(cached, fresh);
}

#[test]
fn caches_do_not_cross_documents_and_outlines_keep_their_meaning() {
    let a = data("క\u{200d}ష क्\u{200c}ष", "");
    let b = data("A different document", "");
    for (source, want) in [(&a, "క\u{200d}ష क्\u{200c}ष"), (&b, "A different document")] {
        let ((doc, _), counts) = measured(false, || AiLayers::new(source).alone().unwrap());
        assert_eq!(counts.0, 1);
        let mut actual = vec![];
        doc.walk(|n| {
            if let NodeKind::Text(t) = &n.kind {
                actual.push(t.plain_text());
            }
        });
        assert_eq!(actual, [want]);
    }
    let mut layers = AiLayers::new(&b);
    assert!(layers.alone().is_ok());
    let page = visible("Printed only", Affine::translate((10.0, 20.0)));
    let cached = layers.layered(page.clone(), vec![], true);
    let fresh = crate::layered_ai(&b, page, vec![], true);
    assert_eq!(cached, fresh);
}

#[test]
fn corrupt_private_encoding_keeps_the_same_errors_and_page_notes() {
    let source = b"%AI12_CompressedData not a zlib stream";
    let mut layers = AiLayers::new(source);
    let first = layers.alone().unwrap_err();
    assert_eq!(first, layers.alone().unwrap_err());
    let page = visible("Untouched page", Affine::IDENTITY);
    let result = layers.layered(page.clone(), vec!["original note".into()], false);
    assert_eq!(result, (page, vec!["original note".into()]));
}

#[test]
fn repeated_large_text_reads_keep_one_parse_with_bounded_per_import_storage() {
    let large = std::env::var_os("VECTNOR_AI_CACHE_BENCH").is_some();
    let n = if large { 2000 } else { 16 };
    let text = "A synthetic story, for repeatable import timing. ".repeat(5);
    let specs: Vec<_> = (0..n).map(|_| (text.as_str(), 0, (8191.5, 8191.5), (0.0, 0.0), 0.0)).collect();
    let source = native_with_text("", &unsplit_document(&text_document(&specs)));
    let mut fresh_ms = vec![];
    let mut cached_ms = vec![];
    for round in 0..if large { 9 } else { 2 } {
        for fresh in if round % 2 == 0 { [false, true] } else { [true, false] } {
            let (ms, counts) = measured(fresh, || {
                let start = std::time::Instant::now();
                let mut text = ReadText::default();
                assert!(std::hint::black_box(text.texts(source.as_bytes()).is_some()));
                assert!(std::hint::black_box(text.texts(source.as_bytes()).is_some()));
                start.elapsed().as_secs_f64() * 1000.0
            });
            assert_eq!(counts.0, if fresh { 2 } else { 1 });
            if round >= 2 {
                if fresh { fresh_ms.push(ms) } else { cached_ms.push(ms) }
            }
        }
    }
    if large {
        eprintln!(
            "AI_TEXT_CACHE_BENCH stories={n} source_bytes={} fresh_ms={fresh_ms:?} cached_ms={cached_ms:?}; wall clock, alternating, two warmup pairs",
            source.len()
        );
    }
}
