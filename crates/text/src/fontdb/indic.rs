//! Indic fallback needs script layout, not just cmap coverage. Explicit font choices and
//! document-owned outline fonts keep the existing shaping path.

use skrifa::raw::TableProvider;
use unicode_script::{Script, UnicodeScript};

use super::FontFace;

// OpenType's current and legacy tags differ from Unicode script names.
// https://learn.microsoft.com/en-us/typography/opentype/spec/scripttags
const TAGS: [(&[u8; 4], &[u8; 4]); 10] = [
    (b"dev2", b"deva"),
    (b"bng2", b"beng"),
    (b"gjr2", b"gujr"),
    (b"gur2", b"guru"),
    (b"knd2", b"knda"),
    (b"mlm2", b"mlym"),
    (b"ory2", b"orya"),
    (b"tml2", b"taml"),
    (b"tel2", b"telu"),
    (b"sinh", b"sinh"),
];

impl FontFace {
    /// Only fallback selection uses this preference. An explicit covering face is still the
    /// user's choice; a missing shaping face must not make formerly visible text disappear.
    pub(super) fn fallback_has_layout(&self, c: char) -> bool {
        let index = match c.script() {
            Script::Devanagari => 0,
            Script::Bengali => 1,
            Script::Gujarati => 2,
            Script::Gurmukhi => 3,
            Script::Kannada => 4,
            Script::Malayalam => 5,
            Script::Oriya => 6,
            Script::Tamil => 7,
            Script::Telugu => 8,
            Script::Sinhala => 9,
            _ => return true,
        };
        self.indic_layout.get_or_init(|| self.indic_layout_mask()) & (1 << index) != 0
    }

    fn indic_layout_mask(&self) -> u16 {
        let Some(font) = self.skrifa() else { return 0 };
        // Harfrust also shapes AAT morx fonts, which do not need an OpenType ScriptList.
        if font.morx().is_ok() {
            return (1 << TAGS.len()) - 1;
        }
        let Ok(gsub) = font.gsub() else { return 0 };
        let Ok(scripts) = gsub.script_list() else { return 0 };
        let mut mask = 0;
        for record in scripts.script_records() {
            let tag = record.script_tag().to_be_bytes();
            for (index, (modern, legacy)) in TAGS.iter().enumerate() {
                if tag == **modern || tag == **legacy {
                    mask |= 1 << index;
                }
            }
        }
        mask
    }
}
