use super::*;
use vectnor_doc::{CharStyle, Justify};
use vectnor_geom::Point;

fn part(text: &str, values: &[Justify]) -> TextObject {
    let mut t = TextObject::point(Point::ZERO, text, CharStyle::default());
    t.set_paragraph_styles(values.iter().map(|justify| ParaStyle { justify: *justify, ..Default::default() }).collect());
    t
}

fn joined(frames: &[&TextObject], later: &[bool], earlier: &[bool]) -> Vec<Justify> {
    story_paras_restyled(frames, later, earlier).into_iter().map(|p| p.justify).collect()
}

#[test]
fn edited_empty_tail_survives_empty_and_occupied_successors() {
    use Justify::*;
    let a = part("a\n", &[Left, Center]);
    let empty = part("", &[Left]);
    let b = part("తెలుగు క్\u{200c}ష క్\u{200d}ష", &[Left]);
    for frames in [vec![&a, &empty], vec![&a, &b], vec![&a, &empty, &b], vec![&a, &empty, &empty]] {
        assert_eq!(joined(&frames, &[], &[true]), [Left, Center]);
        // Callers with no edit provenance retain the next frame's paragraph style.
        assert_eq!(story_paras(&frames, &[]).iter().map(|p| p.justify).collect::<Vec<_>>(), [Left, Left]);
    }
    let edited_b = part("tail", &[Right]);
    assert_eq!(joined(&[&a, &edited_b], &[false, true], &[true]), [Left, Right]);
    assert_eq!(joined(&[&a, &empty, &edited_b], &[false, false, true], &[true]), [Left, Right]);
}

#[test]
fn empty_intermediates_preserve_the_previous_boundary_and_explicit_edits() {
    use Justify::*;
    let a = part("First", &[Right]);
    let empty = part("", &[Left]);
    let tail = part("Tail", &[Left]);
    assert_eq!(joined(&[&a, &empty, &empty], &[], &[]), [Right]);
    assert_eq!(joined(&[&a, &empty, &tail], &[], &[]), [Right]);
    let edited_empty = part("", &[Center]);
    assert_eq!(joined(&[&a, &edited_empty, &empty], &[false, true], &[]), [Center]);
    let with_break = part("First\n", &[Right, Right]);
    assert_eq!(joined(&[&with_break, &edited_empty, &empty, &empty], &[false, true], &[]), [Right, Center]);
    assert_eq!(joined(&[&edited_empty, &empty, &empty], &[true], &[]), [Center]);
    // Without an edited preceding tail, occupied successors still supply a new paragraph's style.
    assert_eq!(joined(&[&with_break, &edited_empty, &tail], &[false, true], &[]), [Right, Left]);
}

#[test]
fn middle_frame_can_win_at_both_boundaries_without_adding_paragraphs() {
    use Justify::*;
    let a = part("a\n", &[Left, Center]);
    let middle = part("b\n", &[Right, JustifyAll]);
    let end = part("c", &[Left]);
    assert_eq!(joined(&[&a, &middle, &end], &[false, true], &[false, true]), [Left, Right, JustifyAll]);
    let empty = part("", &[Left]);
    assert_eq!(joined(&[&a, &empty, &middle, &empty, &end], &[false, false, true], &[true, false, true]), [Left, Right, JustifyAll]);
}
