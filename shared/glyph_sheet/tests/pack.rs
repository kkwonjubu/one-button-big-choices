//! The packing rules of `glyph_sheet::pack` with made-up glyph sizes, and the order rule.

use glyph_sheet::{order, pack, Place, SheetError, GAP, MAX_SHEET_HEIGHT, SHEET_WIDTH};

#[test]
fn rows_start_at_a_new_step_and_when_full() {
    // Two glyphs of step 20, one of step 10: the new step starts a new row.
    let sizes = [(20, 'A', 100, 30), (20, 'B', 50, 40), (10, 'A', 10, 12)];
    let (places, sheets) = pack(&sizes).expect("fits");
    assert_eq!(places[0], Some(Place { sheet: 0, x: GAP, y: GAP }));
    assert_eq!(places[1], Some(Place { sheet: 0, x: GAP + 100 + GAP, y: GAP }));
    assert_eq!(places[2], Some(Place { sheet: 0, x: GAP, y: GAP + 40 + GAP }));
    // Used height 2 + 40 + 2 + 12 + 2 = 58: the sheet is 64 high.
    assert_eq!(sheets, vec![(SHEET_WIDTH, 64)]);

    // A glyph that ends exactly at the gap before the right edge stays in the row; one more px
    // and it starts a new row.
    let w = SHEET_WIDTH - 3 * GAP - 100;
    let (p, _) = pack(&[(5, 'a', 100, 5), (5, 'b', w, 5)]).expect("fits");
    assert_eq!(p[1].unwrap().y, GAP);
    let (p, _) = pack(&[(5, 'a', 100, 5), (5, 'b', w + 1, 5)]).expect("fits");
    assert_eq!(p[1], Some(Place { sheet: 0, x: GAP, y: GAP + 5 + GAP }));
}

#[test]
fn a_row_that_does_not_fit_starts_a_new_sheet() {
    // Rows of 1000 px: two fit into 2048 (2 + 1000 + 2 + 1000 + 2 = 2006), the third does not.
    let sizes = [(30, 'a', 10, 1000), (29, 'a', 10, 1000), (28, 'a', 10, 1000)];
    let (places, sheets) = pack(&sizes).expect("fits");
    assert_eq!(places[2], Some(Place { sheet: 1, x: GAP, y: GAP }));
    assert_eq!(sheets, vec![(SHEET_WIDTH, 2048), (SHEET_WIDTH, 1024)]);
}

#[test]
fn glyphs_without_pixels_take_no_place() {
    let (places, sheets) = pack(&[(10, ' ', 0, 0), (10, 'x', 0, 7)]).expect("fits");
    assert_eq!(places, vec![None, None]);
    assert!(sheets.is_empty());
}

#[test]
fn too_large_and_overflow_give_the_error_value() {
    let big = SHEET_WIDTH - 2 * GAP + 1;
    assert_eq!(
        pack(&[(900, 'W', big, 10)]),
        Err(SheetError::TooLarge { ch: 'W', step: 900, width: big, height: 10 })
    );
    let tall = MAX_SHEET_HEIGHT - 2 * GAP + 1;
    assert!(matches!(pack(&[(900, 'I', 10, tall)]), Err(SheetError::TooLarge { ch: 'I', step: 900, .. })));
    assert_eq!(pack(&[(7, 'q', u32::MAX, 3)]), Err(SheetError::Overflow { ch: 'q', step: 7 }));
    assert_eq!(pack(&[(7, 'q', 3, u32::MAX - 1)]), Err(SheetError::Overflow { ch: 'q', step: 7 }));
}

#[test]
fn order_removes_duplicates_and_sorts() {
    let plan = vec![(10, vec!['b', 'a', 'b']), (30, vec!['z']), (10, vec!['a']), (20, vec!['c'])];
    assert_eq!(order(&plan), vec![(30, 'z'), (20, 'c'), (10, 'a'), (10, 'b')]);
}
