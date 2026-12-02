use crate::tree_common::Random;
use rouge_core::testing::{TestResult, TestUi};
use rouge_core::{Div, FrameStats, Point, Styled, View, div, scroll, text};
use rouge_reactive::{Runtime, Signal, signal};

#[test]
fn editing_text_in_a_fixed_size_panel_visits_only_its_ancestors() {
    let _rt = Runtime::new().enter();
    let edit = |cells: usize| {
        let label = signal(String::from("a"));
        let mut ui = TestUi::new(move || {
            div()
                .size_full()
                .children((0..cells).map(|index| div().h(10.0).child(text(format!("{index}")))))
                .child(
                    div()
                        .w(200.0)
                        .h(40.0)
                        .flex()
                        .child(text(move || label.get())),
                )
        });
        let before = ui.stats();
        label.set(String::from("a longer label"));
        ui.update();
        ui.stats() - before
    };

    let (small, large) = (edit(10), edit(1000));

    assert_eq!(small.layouts, 1);
    assert_eq!(
        large.bounds_visited, small.bounds_visited,
        "the edit costs the same however many siblings the panel has"
    );
    assert_eq!(large.layout_computations, small.layout_computations);
    assert!(large.bounds_visited <= 4, "{large:?}");
}

#[test]
fn content_crossing_a_fixed_size_element_lays_out_like_a_fresh_tree() -> TestResult {
    let _rt = Runtime::new().enter();
    for case in Case::ALL {
        let big = signal(false);
        let mut live = case.mount(big);
        let mut seen = Vec::new();
        for step in [true, false, true] {
            big.set(step);
            live.update();
            let mut fresh = case.mount(big);
            case.act(&mut live)?;
            case.act(&mut fresh)?;
            for name in case.names() {
                assert_eq!(
                    live.rect_of(name)?,
                    fresh.rect_of(name)?,
                    "{case:?} with big content {step}: {name}"
                );
            }
            seen.push(live.rect_of(case.moved())?);
        }
        assert_ne!(seen[0], seen[1], "{case:?} moves {}", case.moved());
    }
    Ok(())
}

#[test]
fn relayout_skips_the_bounds_of_unchanged_neighbours() {
    let _rt = Runtime::new().enter();
    let label = signal(String::from("a"));
    let mut ui = TestUi::new(move || {
        div()
            .size_full()
            .flex()
            .col()
            .child(panel(text(move || label.get())))
            .child(panel(text("b")))
            .child(panel(text("c")))
    });
    let before = ui.stats();

    label.set(String::from("changed"));
    ui.update();

    let work: FrameStats = ui.stats() - before;
    assert_eq!(
        work.bounds_visited, 4,
        "the root, the column, the panel and its text"
    );
}

#[test]
fn random_edits_lay_out_like_a_fresh_tree() -> TestResult {
    let _rt = Runtime::new().enter();
    for seed in 0..16 {
        let mut random = Random(seed);
        let shape = Shape::random(&mut random, &mut 0, 0);
        let knobs: Vec<Signal<usize>> = (0..shape.count()).map(|_| signal(1)).collect();
        let mut live = shape.mount(&knobs);
        for step in 0..16 {
            let knob = random.below(knobs.len());
            knobs[knob].set(random.below(5));
            live.update();
            let mut fresh = shape.mount(&knobs);
            for name in shape.names() {
                assert_eq!(
                    live.rect_of(&name)?,
                    fresh.rect_of(&name)?,
                    "seed {seed}, step {step}: {name}"
                );
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
enum Case {
    ShrinkingFlexItem,
    HoistedAbsolute,
    OverflowingScrollContent,
    CollapsingBlockMargin,
}

impl Case {
    const ALL: [Case; 4] = [
        Case::ShrinkingFlexItem,
        Case::HoistedAbsolute,
        Case::OverflowingScrollContent,
        Case::CollapsingBlockMargin,
    ];

    fn mount(self, big: Signal<bool>) -> TestUi {
        let label = move || {
            let words = move || {
                if big.get() {
                    "wwwwwwwwwwwwwwww ".repeat(40)
                } else {
                    String::new()
                }
            };
            text(words).test_id("label")
        };
        TestUi::new(move || match self {
            Case::ShrinkingFlexItem => div()
                .w(100.0)
                .h(20.0)
                .flex()
                .child(
                    div().w(80.0).h(20.0).test_id("a").child(
                        div()
                            .w(move || if big.get() { 65.0 } else { 0.0 })
                            .h(10.0)
                            .test_id("label"),
                    ),
                )
                .child(div().w(80.0).h(20.0).test_id("b")),
            Case::HoistedAbsolute => div().size_full().relative().child(
                div().w(100.0).h(20.0).flex().test_id("a").child(
                    div()
                        .absolute()
                        .top(30.0)
                        .test_id("b")
                        .child(label())
                        .child(div().w(10.0).h(10.0).test_id("after")),
                ),
            ),
            Case::OverflowingScrollContent => scroll().w(100.0).h(100.0).test_id("a").child(
                div()
                    .w(100.0)
                    .h(20.0)
                    .flex()
                    .items_start()
                    .test_id("b")
                    .child(label().w(100.0)),
            ),
            Case::CollapsingBlockMargin => div().size_full().test_id("root").child(
                div().test_id("outer").child(
                    div()
                        .w(100.0)
                        .h(60.0)
                        .test_id("a")
                        .child(div().mt(10.0).test_id("b").child(label())),
                ),
            ),
        })
    }

    fn act(self, ui: &mut TestUi) -> TestResult {
        if let Case::OverflowingScrollContent = self {
            ui.scroll_on("a", Point::new(0.0, -10_000.0))?;
            ui.run(1.0);
        }
        Ok(())
    }

    fn names(self) -> Vec<&'static str> {
        match self {
            Case::HoistedAbsolute => vec!["a", "b", "label", "after"],
            Case::CollapsingBlockMargin => vec!["root", "outer", "a", "b", "label"],
            _ => vec!["a", "b", "label"],
        }
    }

    fn moved(self) -> &'static str {
        match self {
            Case::ShrinkingFlexItem => "b",
            Case::HoistedAbsolute => "after",
            Case::OverflowingScrollContent | Case::CollapsingBlockMargin => "label",
        }
    }
}

fn panel(child: impl View) -> impl View {
    div().w(200.0).h(40.0).flex().child(child)
}

#[derive(Clone, Copy)]
enum Display {
    Block,
    Row,
    Column,
    Scroll,
    Text,
}

#[derive(Clone, Copy)]
enum Extent {
    Auto,
    Fixed(f32),
    Knob,
    Full,
}

#[derive(Clone, Copy)]
enum Position {
    Static,
    Relative,
    Absolute,
}

#[derive(Clone)]
struct Shape {
    index: usize,
    display: Display,
    width: Extent,
    height: Extent,
    min_zero: bool,
    position: Position,
    margin: bool,
    children: Vec<Shape>,
}

impl Shape {
    fn random(random: &mut Random, next: &mut usize, depth: usize) -> Shape {
        let index = *next;
        *next += 1;
        let display = match (depth, random.below(5)) {
            (0, _) => Display::Block,
            (3, _) | (_, 4) => Display::Text,
            (_, 0) => Display::Block,
            (_, 1) => Display::Row,
            (_, 2) => Display::Column,
            _ => Display::Scroll,
        };
        let extent = |random: &mut Random| match random.below(4) {
            0 => Extent::Fixed(40.0 + random.below(4) as f32 * 30.0),
            1 => Extent::Knob,
            2 => Extent::Full,
            _ => Extent::Auto,
        };
        let (width, height) = match display {
            Display::Scroll => (Extent::Fixed(120.0), Extent::Fixed(80.0)),
            _ if depth == 0 => (Extent::Full, Extent::Full),
            _ => (extent(random), extent(random)),
        };
        let children = match display {
            Display::Text => Vec::new(),
            _ => (0..=random.below(4))
                .map(|_| Shape::random(random, next, depth + 1))
                .collect(),
        };
        Shape {
            index,
            display,
            width,
            height,
            min_zero: depth > 0 && random.below(3) == 0,
            position: match random.below(8) {
                0 if depth > 0 => Position::Absolute,
                1 | 2 => Position::Relative,
                _ => Position::Static,
            },
            margin: depth > 0 && random.below(3) == 0,
            children,
        }
    }

    fn count(&self) -> usize {
        1 + self.children.iter().map(Shape::count).sum::<usize>()
    }

    fn names(&self) -> Vec<String> {
        let mut names = vec![format!("n{}", self.index)];
        if let Display::Text = self.display {
            names.push(format!("t{}", self.index));
        }
        names.extend(self.children.iter().flat_map(Shape::names));
        names
    }

    fn mount(&self, knobs: &[Signal<usize>]) -> TestUi {
        let (shape, knobs) = (self.clone(), knobs.to_vec());
        TestUi::new(move || shape.view(&knobs))
    }

    fn view(&self, knobs: &[Signal<usize>]) -> Div {
        let knob = knobs[self.index];
        let element = match self.display {
            Display::Block => div(),
            Display::Row => div().flex(),
            Display::Column => div().flex().col(),
            Display::Scroll => scroll(),
            Display::Text => div().child(
                text(move || "word ".repeat(knob.get() * 3)).test_id(format!("t{}", self.index)),
            ),
        };
        let element = match self.width {
            Extent::Auto => element,
            Extent::Fixed(width) => element.w(width),
            Extent::Knob => element.w(move || 20.0 + knob.get() as f32 * 15.0),
            Extent::Full => element.w_full(),
        };
        let element = match self.height {
            Extent::Auto => element,
            Extent::Fixed(height) => element.h(height),
            Extent::Knob => element.h(move || 10.0 + knob.get() as f32 * 10.0),
            Extent::Full => element.h_full(),
        };
        let element = if self.min_zero {
            element.min_w(0.0)
        } else {
            element
        };
        let element = match self.position {
            Position::Static => element,
            Position::Relative => element.relative(),
            Position::Absolute => element.absolute().top(4.0).left(6.0),
        };
        let element = if self.margin {
            element.mt(8.0)
        } else {
            element
        };
        element
            .test_id(format!("n{}", self.index))
            .children(self.children.iter().map(|child| child.view(knobs)))
    }
}
