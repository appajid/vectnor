//! Document-owned file-font resources, separate from installed and fallback fonts.
use super::*;

fn has_file_fonts(n: &vectnor_doc::Node) -> bool {
    matches!(&n.kind, vectnor_doc::NodeKind::Text(t) if t.file_fonts.is_some())
        || n.mask.as_ref().is_some_and(|mask| has_file_fonts(&mask.art))
        || n.children().is_some_and(|c| c.iter().any(|n| has_file_fonts(n)))
}

impl FontDb {
    /// A style's validated carried font, else its named installed face or substitute.
    pub fn style_face(&self, st: &vectnor_doc::CharStyle) -> Option<Arc<FontFace>> {
        if let Some(id) = st.file_font_id
            && let Some(face) = self.read_file_faces().by_id.get(&id).and_then(std::sync::Weak::upgrade)
        {
            return Some(face);
        }
        self.face_version(&st.font_family, &st.font_style, st.font_version.as_deref())
    }
    /// Admit a font resource, sharing its bytes. Its blob and returned face own the admission.
    /// Invalid fonts and the live-face cap return `None`; document keys are never identities.
    pub fn keep_file_font(&self, blob: &vectnor_doc::ImageBlob) -> Option<Arc<FontFace>> {
        self.keep_file_font_up_to(blob, MAX_FILE_FACES)
    }

    pub(super) fn keep_file_font_up_to(&self, blob: &vectnor_doc::ImageBlob, limit: usize) -> Option<Arc<FontFace>> {
        // Drop this short-lived resource lock before touching registry locks.
        let cached = {
            let mut owner = blob.file_font.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if blob.mime != vectnor_doc::FILE_FONT_MIME {
                *owner = None;
                return None;
            }
            if owner.as_ref().is_some_and(|face| !std::ptr::eq(face.bytes(), blob.bytes.as_slice()) && face.bytes() != blob.bytes.as_slice()) {
                *owner = None;
            }
            owner.clone()
        };
        if let Some(cached) = cached
            && let Some(face) = self.read_file_faces().by_id.get(&cached.id()).and_then(std::sync::Weak::upgrade)
            && std::ptr::eq::<dyn vectnor_doc::FileFontFace>(face.as_ref(), cached.as_ref())
        {
            return Some(face);
        }
        let face = self.admit_file_font(blob, limit)?;
        // No registry lock is held here; only resource owners, never weak bindings, keep slots.
        *blob.file_font.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(face.clone());
        Some(face)
    }

    fn admit_file_font(&self, blob: &vectnor_doc::ImageBlob, limit: usize) -> Option<Arc<FontFace>> {
        if blob.bytes.len() > 32 * 1024 * 1024 {
            return None;
        }
        let allocation = Arc::as_ptr(&blob.bytes) as usize;
        if let Some(face) = self.read_file_faces().by_blob.get(&allocation).and_then(std::sync::Weak::upgrade) {
            return Some(face);
        }
        let key = vectnor_doc::links::hash_bytes(&blob.bytes);
        let mut faces = self.file_faces.write().unwrap_or_else(|e| e.into_inner());
        if let Some(face) = faces
            .by_key
            .get(&key)
            .and_then(|bucket| bucket.iter().filter_map(std::sync::Weak::upgrade).find(|face| face.data() == blob.bytes.as_slice()))
        {
            return Some(face);
        }
        // Reap on admission, including dead hash buckets, so closed documents recover allowance.
        faces.by_id.retain(|_, face| face.strong_count() != 0);
        faces.by_blob.retain(|_, face| face.strong_count() != 0);
        faces.by_key.retain(|_, bucket| {
            bucket.retain(|face| face.strong_count() != 0);
            !bucket.is_empty()
        });
        if faces.by_id.len() >= limit {
            return None;
        }
        let (i, spec) = enumerate_faces(&blob.bytes).into_iter().next()?;
        let face = Arc::new(make_face(FontBytes::Owned(blob.bytes.clone()), i, spec, None)?);
        faces.by_id.insert(face.id, Arc::downgrade(&face));
        faces.by_blob.insert(allocation, Arc::downgrade(&face));
        faces.by_key.entry(key).or_default().push(Arc::downgrade(&face));
        self.generation.fetch_add(1, Ordering::Relaxed);
        Some(face)
    }

    /// Bind only references whose owning document actually carries the bytes. A serialized
    /// reference without its blob cannot borrow a font another document loaded.
    /// Keep owned fallbacks bound even while an installed exact face wins, in case it is removed.
    /// The return value says whether every active reference was admitted.
    pub fn bind_file_fonts<'a>(&self, t: &mut vectnor_doc::TextObject, image: impl Fn(&str) -> Option<&'a vectnor_doc::ImageBlob>) -> bool {
        let mut resources: Vec<(String, Arc<dyn vectnor_doc::FileFontFace>)> = vec![];
        let mut complete = true;
        for font in t.file_fonts_in_use() {
            if !t.runs.iter().any(|r| r.style.font_family == font.family && r.style.font_style == font.style)
                || resources.iter().any(|(key, _)| *key == font.key)
            {
                continue;
            }
            let face = image(&font.key).and_then(|blob| self.keep_file_font(blob));
            if let Some(face) = face {
                resources.push((font.key.clone(), face));
            } else {
                complete = false;
            }
        }
        if let Some(fonts) = t.file_fonts.as_mut()
            && fonts.bind(resources)
        {
            t.cached_bounds = None;
            t.cached_baselines.clear();
            self.generation.fetch_add(1, Ordering::Relaxed);
        }
        complete
    }

    /// Bind text throughout a resource tree, including opacity masks, reporting rejected fonts.
    pub fn bind_node_file_fonts<'a>(&self, n: &mut vectnor_doc::Node, image: &impl Fn(&str) -> Option<&'a vectnor_doc::ImageBlob>) -> Vec<String> {
        fn visit<'a>(
            db: &FontDb,
            n: &mut vectnor_doc::Node,
            image: &impl Fn(&str) -> Option<&'a vectnor_doc::ImageBlob>,
            warnings: &mut Vec<String>,
        ) {
            if let vectnor_doc::NodeKind::Text(t) = &mut n.kind
                && !db.bind_file_fonts(t, image)
            {
                for font in t.file_fonts_in_use() {
                    if t.runs.iter().any(|r| r.style.font_family == font.family && r.style.font_style == font.style)
                        && t.file_fonts.as_ref().is_none_or(|fonts| fonts.face(&font.key).is_none())
                        && db.resolve(&font.family, &font.style).is_none_or(|(_, m)| m != FontMatch::Exact)
                    {
                        let note = format!(
                            "the file font {} {} could not be used (missing, invalid or live-font limit reached); its text uses a substitute",
                            font.family, font.style
                        );
                        if !warnings.contains(&note) {
                            warnings.push(note);
                        }
                    }
                }
            }
            if let Some(mask) = n.mask.as_mut()
                && has_file_fonts(&mask.art)
            {
                visit(db, Arc::make_mut(&mut mask.art), image, warnings);
            }
            for child in n.children_mut().into_iter().flatten().filter(|n| has_file_fonts(n)) {
                visit(db, Arc::make_mut(child), image, warnings);
            }
        }
        let mut warnings = vec![];
        visit(self, n, image, &mut warnings);
        warnings
    }

    /// Establish document ownership before layout; unrelated blobs never enter the font cache.
    pub fn bind_document_file_fonts(&self, doc: &mut vectnor_doc::Document) -> Vec<String> {
        let vectnor_doc::Document { layers, symbols, patterns, pattern_edit, images, .. } = doc;
        let trees = layers.iter_mut().chain(symbols.iter_mut().map(|s| &mut s.art));
        let patterns = patterns.iter_mut().chain(pattern_edit.iter_mut().filter_map(|pe| pe.original.as_mut()));
        let mut warnings = vec![];
        for root in trees.chain(patterns.flat_map(|p| &mut p.art)).filter(|n| has_file_fonts(n)) {
            for note in self.bind_node_file_fonts(Arc::make_mut(root), &|key| images.get(key)) {
                if !warnings.contains(&note) {
                    warnings.push(note);
                }
            }
        }
        warnings
    }

    /// Is `id` a live file-font resource?
    pub fn is_file_font(&self, id: u32) -> bool {
        self.read_file_faces().by_id.get(&id).is_some_and(|face| face.strong_count() != 0)
    }

    pub(super) fn read_file_faces(&self) -> std::sync::RwLockReadGuard<'_, FileFaces> {
        self.file_faces.read().unwrap_or_else(|e| e.into_inner())
    }

    /// For each run of `t`, the font a file carried that draws it ([`vectnor_doc::FileFonts`]):
    /// while its text is the file's, the font the run names isn't available as named (missing, or
    /// another style of its family stands in) and the font kept for that family and style is
    /// bound to its owning blob. `None` for runs drawn in their named font or substitute;
    /// empty when none is drawn in such a font.
    pub fn file_faces(&self, t: &vectnor_doc::TextObject) -> Vec<Option<Arc<FontFace>>> {
        if t.file_fonts.is_none() {
            return vec![];
        }
        let fonts = t.file_fonts_in_use();
        if fonts.is_empty() {
            return vec![];
        }
        // Each family and style's answer once: a line has a run per character it spaces apart.
        let mut known: Vec<(&str, &str, Option<Arc<FontFace>>)> = vec![];
        let mut out = Vec::with_capacity(t.runs.len());
        for r in &t.runs {
            let (family, style) = (r.style.font_family.as_str(), r.style.font_style.as_str());
            let face = match known.iter().find(|(f, s, _)| *f == family && *s == style) {
                Some((.., face)) => face.clone(),
                None => {
                    let face = fonts
                        .iter()
                        .find(|f| f.family == family && f.style == style)
                        .filter(|_| self.resolve(family, style).is_none_or(|(_, m)| m != FontMatch::Exact))
                        .and_then(|f| t.file_fonts.as_ref()?.face(&f.key))
                        .and_then(|face| self.read_file_faces().by_id.get(&face.id()).and_then(std::sync::Weak::upgrade));
                    known.push((family, style, face.clone()));
                    face
                }
            };
            out.push(face);
        }
        if out.iter().all(Option::is_none) { vec![] } else { out }
    }
}
