//! One editing copy's text, shared by native opening, page-assisted building and frame recovery.
use super::*;

#[derive(Default)]
pub(super) struct ReadText {
    // Some(None) records absent or unreadable text, so failed reads are not repeated either.
    texts: Option<Option<Texts>>,
}

#[cfg(test)]
thread_local! {
    pub(crate) static READ_AFRESH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static STRUCTURE_READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    pub(crate) static PRIVATE_DECODES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn reading_afresh() -> bool {
    #[cfg(test)]
    {
        READ_AFRESH.get()
    }
    #[cfg(not(test))]
    {
        false
    }
}

impl ReadText {
    pub(super) fn texts(&mut self, data: &[u8]) -> Option<&Texts> {
        if reading_afresh() {
            self.texts = None;
        }
        self.texts.get_or_insert_with(|| Texts::read(data)).as_ref()
    }
}

/// Prepared AI editing data for one import. Reuse the same value for the native attempt and
/// page fallback. Its data and caches never outlive that import or cross document boundaries.
pub struct AiLayers {
    data: Result<Vec<u8>, String>,
    text: ReadText,
    // A structural parse failure depends only on these bytes, not the visible page.
    unread: Option<String>,
}

impl AiLayers {
    pub fn new(private: &[u8]) -> Self {
        #[cfg(test)]
        PRIVATE_DECODES.set(PRIVATE_DECODES.get() + 1);
        Self { data: ai::decode_private(private), text: ReadText::default(), unread: None }
    }

    fn build(&mut self, visible: Option<&Document>, outlined: bool) -> Result<(Document, Vec<String>), String> {
        let data = self.data.as_deref().map_err(Clone::clone)?;
        if !reading_afresh()
            && let Some(why) = &self.unread
        {
            return Err(why.clone());
        }
        #[cfg(test)]
        STRUCTURE_READS.set(STRUCTURE_READS.get() + 1);
        let structure = match ai::read(data) {
            Ok(structure) => structure,
            Err(why) => {
                self.unread = Some(why.clone());
                return Err(why);
            }
        };
        build_structure(data, structure, visible, Page::Artboard, outlined, &mut self.text)
    }

    /// Build from native data alone. As before, partial native data returns its loss notes;
    /// the caller decides whether it needs the PDF page before accepting the result.
    pub fn alone(&mut self) -> Result<(Document, Vec<String>), String> {
        self.build(None, false)
    }

    /// Finish with the PDF artwork, retaining the original frame recovery and warning order.
    pub fn layered(mut self, visible: Document, warnings: Vec<String>, outlined: bool) -> (Document, Vec<String>) {
        let Ok(data) = &self.data else { return (visible, warnings) };
        if !has_layers(data) {
            return (visible, warnings);
        }
        match self.build(Some(&visible), outlined) {
            Ok((done, notes)) => {
                let mut all = warnings;
                all.extend(notes.into_iter().filter(|n| !all.contains(n)).collect::<Vec<_>>());
                (done, all)
            }
            Err(why) => {
                let (mut visible, mut all) = (visible, warnings);
                if !outlined && let Ok(data) = &self.data {
                    let restored = text_frames::recover(data, &mut visible, &mut self.text);
                    if restored > 0 {
                        all.push(format!("{restored} original text frames restored from AI editing data; other artwork uses the PDF part"));
                    }
                }
                all.push(format!("{LAYERS_UNREAD} from its editing data ({why}): they come from its PDF part"));
                (visible, all)
            }
        }
    }
}

#[cfg(test)]
mod tests;
