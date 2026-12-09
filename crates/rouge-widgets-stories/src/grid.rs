use crate::support::{noted, spec, wide_page};
use rouge::core::{Ground, Ink, Styled, View, container_size, div, is_compact, text, view};
use rouge::widgets::tokens::{GRID_COLUMNS, GRID_GUTTER, GRID_MARGIN, ROW_HEIGHT, Radius, Space};
use rouge::widgets::{
    FontRole, UiStyles, column_grid, grid_cell, grid_overlay, reading_cell, reading_span,
};
use rouge_stories::{Controls, Stories};

const FULL: f32 = f32::INFINITY;
const LAYOUTS: [&[u16]; 5] = [&[12], &[8, 4], &[6, 6], &[4, 4, 4], &[3, 3, 3, 3]];
const WIDTHS: [f32; 5] = [640.0, 900.0, 1248.0, 1600.0, 2400.0];
const PARAGRAPH: &str = "A reading column is the widest centred span whose lines stay short enough to read. As the window grows the span narrows by two columns at a time, so the text stays centred on the grid and never runs wider than the measure.";

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Grid/Columns", columns)
        .story("Foundations/Grid/Reading", reading)
}

fn columns(controls: Controls) -> impl View {
    let overlay = controls.bool("overlay", true);
    let compact = is_compact();
    let rows = LAYOUTS.map(|spans| {
        let cells = spans.iter().map(|span| {
            view! {
                <grid_cell span={*span}>{block(format!("span {span}"), format!("span-{span}"))}</grid_cell>
            }
        });
        view! { <column_grid gap_y=Space::X3>{..cells}</column_grid> }
    });
    let placed = view! {
        <column_grid>
            <grid_cell span=6 start=4>{block("span 6, start 4".to_owned(), "placed".to_owned())}</grid_cell>
        </column_grid>
    };
    let note = format!(
        "{GRID_COLUMNS} columns. Each cell has a {} px margin, so content in neighbouring cells is one {} px gutter apart and starts on a column edge. In a compact window every cell takes the full width and the overlay is hidden.",
        GRID_MARGIN.px(),
        GRID_GUTTER.px()
    );
    let grid = view! {
        <div relative flex col gap=Space::X3 py=Space::X3>
            {..rows}
            {placed}
            {grid_overlay(move || overlay.get() && !compact.get())}
        </div>
    };
    wide_page(FULL, noted(Space::X6, note).child(grid))
}

fn block(label: String, id: String) -> impl View {
    view! {
        <div flex items_center justify_center h=ROW_HEIGHT rounded=Radius::Inner bg=Ground::Surface
             border=1.0 border_color=Ink::Border test_id=id>
            <text small secondary font=FontRole::Code no_wrap>{label}</text>
        </div>
    }
}

fn reading(controls: Controls) -> impl View {
    let measure = controls.number("max width", 560.0, 320.0..=960.0);
    let overlay = controls.bool("overlay", true);
    let (size, compact) = (container_size(), is_compact());
    let span = move || reading_span(size.get().width, measure.get().round());
    let formula = move || {
        format!(
            "reading_span({}, {}) = {}",
            size.get().width.round(),
            measure.get().round(),
            span()
        )
    };
    let table = WIDTHS.map(|width| {
        let span = move || format!("span {}", reading_span(width, measure.get().round()));
        spec(format!("{width} px"), span).h(ROW_HEIGHT)
    });
    let content = view! {
        <div flex col gap=Space::X6>
            <div relative flex col py=Space::X3>
                <column_grid>
                    <reading_cell span={span}>
                        <div flex col gap=Space::X3 test_id="reading">
                            <text small accent font=FontRole::Code>{formula}</text>
                            <text reading primary>{PARAGRAPH}</text>
                        </div>
                    </reading_cell>
                </column_grid>
                {grid_overlay(move || overlay.get() && !compact.get())}
            </div>
            <column_grid>
                <reading_cell span={span}>
                    <div flex col>
                        <text label secondary>"The span at other widths"</text>
                        <div flex col pt=Space::X2>{..table}</div>
                    </div>
                </reading_cell>
            </column_grid>
        </div>
    };
    wide_page(FULL, content)
}
