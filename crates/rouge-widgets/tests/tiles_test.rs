use rouge_core::Rect;
use rouge_core::testing::TestResult;
use rouge_core::{Styled, div, text};
use rouge_widgets::Side;
use rouge_widgets::tiles::{Axis, Branch, Layout, LayoutError, TileId};
use rouge_widgets::{Tiles, testing::component_test};
use serde_json::{from_value, json};
use std::error::Error;

#[test]
fn edits_keep_every_tile_in_one_place_and_collapse_empty_panes() -> TestResult {
    let [a, b, c] = tiles()?;
    let layout = Layout::Empty.with_tab(a, None)?.with_tab(b, Some(a))?;
    assert_eq!(layout, pane(&[a, b], b));
    let layout = layout.with_split(a, b, Side::Right)?;
    assert_eq!(
        layout,
        split(Axis::Horizontal, pane(&[a], a), pane(&[b], b))
    );
    let layout = layout.with_split(b, c, Side::Top)?;
    let right = split(Axis::Vertical, pane(&[c], c), pane(&[b], b));
    assert_eq!(layout, split(Axis::Horizontal, pane(&[a], a), right));
    let layout = layout.with_tab(c, Some(a))?;
    let two = split(Axis::Horizontal, pane(&[a, c], c), pane(&[b], b));
    assert_eq!(layout, two, "the emptied pane is gone");
    let layout = layout.without(c)?;
    assert_eq!(
        layout.first_selected(),
        Some(a),
        "its neighbour is selected"
    );
    assert_eq!(layout.without(a)?.without(b)?, Layout::Empty);
    Ok(())
}

#[test]
fn an_invalid_edit_is_refused() -> TestResult {
    let [a, b, c] = tiles()?;
    let layout = split(Axis::Horizontal, pane(&[a], a), pane(&[b], b));
    let against = LayoutError::AgainstItself(a);
    assert_eq!(layout.with_split(a, a, Side::Left), Err(against));
    assert_eq!(
        layout.with_split(c, a, Side::Left),
        Err(LayoutError::Unknown(c))
    );
    assert_eq!(layout.selecting(c), Err(LayoutError::Unknown(c)));
    assert_eq!(
        layout.with_ratio(&[Branch::First], 0.5),
        Err(LayoutError::NoSplit)
    );
    assert!(matches!(
        layout.with_ratio(&[], f32::NAN),
        Err(LayoutError::BadRatio(_))
    ));
    assert_eq!(layout.with_ratio(&[], 0.0), Err(LayoutError::BadRatio(0.0)));
    let twice = split(Axis::Vertical, pane(&[a], a), pane(&[a, b], b));
    assert_eq!(twice.normalized(), Err(LayoutError::Duplicate(a)));
    let stray = LayoutError::BadSelection(c);
    assert_eq!(pane(&[a], c).normalized(), Err(stray));
    Ok(())
}

#[test]
fn a_layout_solves_into_whole_pixels_that_cover_the_area() -> TestResult {
    let [a, b, c] = tiles()?;
    let right = split(Axis::Vertical, pane(&[b], b), pane(&[c], c));
    let layout = split(Axis::Horizontal, pane(&[a], a), right).with_ratio(&[], 0.333)?;
    let frames = layout.solve(Rect::new(0.0, 0.0, 1000.0, 601.0));
    let bounds: Vec<Rect> = frames.panes.iter().map(|pane| pane.bounds).collect();
    let expected = [
        Rect::new(0.0, 0.0, 333.0, 601.0),
        Rect::new(333.0, 0.0, 667.0, 301.0),
        Rect::new(333.0, 301.0, 667.0, 300.0),
    ];
    assert_eq!(bounds, expected);
    assert_eq!(frames.dividers[1].path, [Branch::Second]);
    let squeezed = layout.with_ratio(&[], 0.05)?;
    let frames = squeezed.solve(Rect::new(0.0, 0.0, 1000.0, 600.0));
    assert_eq!(
        frames.panes[0].bounds.size.width, 120.0,
        "a pane stays usable"
    );
    Ok(())
}

#[rouge_core::test]
fn arranging_a_view_places_every_open_tile_or_changes_nothing() -> TestResult {
    let (_ui, view) = component_test().build_with(|| {
        let view = Tiles::new();
        (div().size_full().child(view.view()), view)
    });
    let a = view.open("Task", || text("Task"))?;
    let b = view.open("Task", || text("Task"))?;
    let before = view.layout();
    let unplaced = LayoutError::Unplaced(b);
    assert_eq!(view.arrange(pane(&[a], a)), Err(unplaced));
    let [.., unknown] = tiles()?;
    let strange = pane(&[a, b, unknown], a);
    assert_eq!(view.arrange(strange), Err(LayoutError::Unknown(unknown)));
    assert_eq!(view.layout(), before);
    let empty = Layout::Pane {
        tabs: Vec::new(),
        selected: a,
    };
    view.arrange(split(Axis::Vertical, pane(&[b, a], a), empty))?;
    assert_eq!(view.layout(), pane(&[b, a], a));
    Ok(())
}

fn tiles() -> Result<[TileId; 3], Box<dyn Error>> {
    Ok(from_value(json!([101, 102, 103]))?)
}

fn pane(tabs: &[TileId], selected: TileId) -> Layout {
    Layout::Pane {
        tabs: tabs.to_vec(),
        selected,
    }
}

fn split(axis: Axis, first: Layout, second: Layout) -> Layout {
    Layout::Split {
        axis,
        ratio: 0.5,
        first: Box::new(first),
        second: Box::new(second),
    }
}
