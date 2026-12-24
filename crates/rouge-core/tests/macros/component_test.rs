use crate::common::row_widths;
use rouge_core::testing::{TestResult, TestUi};
use rouge_core::{
    AnyView, BuildCx, Color, Div, IntoProp, Prop, Size, StyleDelta, Styled, View, component, div,
    text, view,
};
use rouge_reactive::{Callback, signal};
use std::panic::Location;
use std::rc::Rc;

#[rouge_core::test]
fn attributes_matching_parameters_become_arguments_in_declaration_order() -> TestResult {
    let mut ui = TestUi::new(|| {
        view! {
            <div flex size_full>
                <bar height=10.0 width=30.0/>
                <bar width=20.0 height=10.0 ml=5.0 test_id="second"/>
            </div>
        }
    });
    assert_eq!(row_widths(&mut ui), [30.0]);
    let second = ui.rect_of("second")?;
    assert_eq!((second.origin.x, second.size.width), (35.0, 20.0));
    Ok(())
}

#[rouge_core::test]
fn a_bare_attribute_naming_a_parameter_is_shorthand_for_a_variable() {
    let mut ui = TestUi::new(|| {
        let (width, height) = (25.0, 10.0);
        view! {
            <div flex size_full>
                <bar width height/>
            </div>
        }
    });
    assert_eq!(row_widths(&mut ui), [25.0]);
}

#[rouge_core::test]
fn view_children_are_passed_as_one_argument() -> TestResult {
    let mut ui = TestUi::new(|| {
        view! {
            <div flex size_full items_start>
                <labeled name="pair">
                    <bar width=10.0 height=10.0/>
                    <bar width=20.0 height=10.0/>
                </labeled>
            </div>
        }
    });
    let pair = ui.rect_of("pair")?;
    assert_eq!(pair.size.width, 30.0, "both children land inside");
    Ok(())
}

#[rouge_core::test]
fn closure_children_receive_let_bindings() {
    let mut ui = TestUi::new(|| {
        view! {
            <repeat times=3 let:index>
                <bar width={(index + 1) as f32 * 10.0} height=10.0/>
            </repeat>
        }
    });
    assert_eq!(row_widths(&mut ui), [10.0, 20.0, 30.0]);
}

#[rouge_core::test]
fn value_children_pass_a_single_child_as_is() -> TestResult {
    let name = signal("short");
    let mut ui = TestUi::new(|| {
        view! {
            <div flex size_full items_start>
                <caption>"{name} caption"</caption>
            </div>
        }
    });
    let before = ui.rect_of("caption")?.size.width;
    name.set("a much longer");
    ui.update();
    let after = ui.rect_of("caption")?.size.width;
    assert!(after > before);
    Ok(())
}

#[rouge_core::test]
fn components_without_children_parameters_receive_content_as_child_views() {
    let mut ui = TestUi::new(|| {
        view! {
            <row>
                <bar width=10.0 height=10.0/>
                <bar width=20.0 height=10.0/>
            </row>
        }
    });
    assert_eq!(row_widths(&mut ui), [10.0, 20.0]);
}

#[rouge_core::test]
fn components_are_imported_like_functions_from_other_modules() {
    let mut ui = TestUi::new(|| {
        view! {
            <row>
                <parts::square side=10.0/>
                <square side=10.0/>
            </row>
        }
    });
    assert_eq!(row_widths(&mut ui), [10.0, 10.0]);
}

#[rouge_core::test]
fn optional_and_defaulted_parameters_may_be_left_out() {
    let mut ui = TestUi::new(|| {
        let known = Some(15.0);
        view! {
            <row>
                <block/>
                <block width=20.0/>
                <block width?=known wide/>
                <block label="named" tall/>
                <tinted shade={move || Color::RED}/>
                <tinted/>
                <owned>"converted"</owned>
            </row>
        }
    });
    assert_eq!(row_widths(&mut ui), [10.0, 20.0, 30.0]);
    assert!(ui.bounds_of("tinted").is_some());
    assert!(ui.bounds_of("converted").is_some());
    assert_eq!(ui.bounds_of("named").map(|b| b.size.height), Some(20.0));
}

#[rouge_core::test]
fn attributes_apply_conditionally_with_question_and_when() {
    let mut ui = TestUi::new(|| {
        let (wide, none) = (Some(40.0), None::<f32>);
        view! {
            <div flex size_full items_start>
                <div h=10.0 w=10.0 flex_none w?=wide/>
                <div h=10.0 w=10.0 flex_none w?=none/>
                <div h=10.0 w=10.0 flex_none when:w_full=false/>
                <div h=10.0 w=10.0 flex_none when:w=(true, 15.0) when:h=(false, 99.0)/>
                <div h=10.0 w=10.0 when:flex_none=true when:w_full=true/>
            </div>
        }
    });
    assert_eq!(row_widths(&mut ui), [40.0, 10.0, 10.0, 15.0, 200.0]);
}

#[rouge_core::test]
fn branches_of_different_view_types_are_erased() {
    let mut ui = TestUi::new(|| {
        let (first, second, kind) = (true, false, 2);
        view! {
            <div flex size_full items_start>
                {if first { bar(10.0, 10.0) } else { text("no") }}
                {if second { bar(99.0, 10.0) }}
                {match kind {
                    1 => text("one"),
                    _ => bar(30.0, 10.0),
                }}
                {Some(bar(5.0, 10.0))}
                {()}
            </div>
        }
    });
    assert_eq!(row_widths(&mut ui), [10.0, 30.0, 5.0]);
}

#[test]
fn components_see_their_call_site_as_the_caller() {
    assert_eq!(located().line(), line!());
}

#[rouge_core::test]
fn a_struct_component_builds_from_its_required_fields_alone() {
    let mut ui = TestUi::new(|| view! { <row><gauge name="plain" level=10.0/></row> });
    assert_eq!(row_widths(&mut ui), [10.0]);
    assert_eq!(ui.bounds_of("plain").map(|b| b.size.height), Some(10.0));
}

#[rouge_core::test]
fn a_struct_component_has_a_setter_for_each_field_that_is_not_required() -> TestResult {
    let (level, clicks) = (signal(10.0), signal(0));
    let mut ui = TestUi::new(|| {
        gauge("full".to_owned(), level)
            .scale(2.0)
            .thickness(15.0)
            .doubled()
            .note("noted")
            .leading(div().size(5.0).test_id("leading"))
            .on_click(move || clicks.update(|count| *count += 1))
    });
    assert_eq!(ui.rect_of("full")?.size, Size::new(40.0, 15.0));
    assert!(ui.bounds_of("noted").is_some());
    assert!(ui.bounds_of("leading").is_some());
    level.set(20.0);
    ui.update();
    assert_eq!(ui.rect_of("full")?.size.width, 80.0, "a prop stays live");
    ui.click_on("full")?;
    assert_eq!(clicks.get(), 1);
    Ok(())
}

#[rouge_core::test]
fn a_struct_component_forwards_styles_and_keeps_handwritten_setters() -> TestResult {
    let mut ui = TestUi::new(|| {
        view! {
            <row>
                <gauge name="styled" level=10.0 doubled at_most=15.0 ml=5.0/>
            </row>
        }
    });
    let styled = ui.rect_of("styled")?;
    assert_eq!((styled.origin.x, styled.size.width), (5.0, 15.0));
    Ok(())
}

#[rouge_core::test]
fn a_struct_component_may_be_generic() {
    let mut ui = TestUi::new(|| view! { <row><measured side={|| 12.0} doubled/></row> });
    assert_eq!(row_widths(&mut ui), [24.0]);
}

#[rouge_core::test]
fn a_struct_component_boxes_the_closures_it_is_given() {
    let mut ui = TestUi::new(|| {
        view! {
            <repeated times=2 grow={|side| side * 2.0} let:index>
                <bar width={(index + 1) as f32 * 10.0} height=10.0/>
            </repeated>
        }
        .footer(|| bar(7.0, 10.0))
    });
    assert_eq!(row_widths(&mut ui), [10.0, 20.0, 7.0]);
    assert_eq!(ui.bounds_of("grown").map(|b| b.size.height), Some(20.0));
}

mod parts {
    use rouge_core::{Div, Styled, component, div};

    #[component]
    pub(crate) fn square(side: f32) -> Div {
        div().size(side)
    }
}

use parts::square;

#[component]
fn bar(width: f32, height: f32) -> Div {
    div().w(width).h(height)
}

#[component]
fn labeled(name: &'static str, children: impl View) -> Div {
    div().flex().test_id(name).child(children)
}

#[component]
fn repeat<T: View>(times: usize, children: impl Fn(usize) -> T + 'static) -> Div {
    div().flex().size_full().children((0..times).map(children))
}

#[component]
fn caption<U>(children: impl IntoProp<String, U>) -> Div {
    div().test_id("caption").child(text(children))
}

#[component]
fn row() -> Div {
    div().flex().size_full()
}

#[component]
fn located() -> &'static Location<'static> {
    Location::caller()
}

#[component]
fn block(
    width: Option<f32>,
    #[prop(default)] wide: bool,
    #[prop(default)] tall: bool,
    #[prop(into)] label: Option<String>,
) -> Div {
    let width = width.unwrap_or(10.0) * if wide { 2.0 } else { 1.0 };
    let block = div().w(width).h(if tall { 20.0 } else { 10.0 }).flex_none();
    match label {
        Some(label) => block.test_id(label),
        None => block,
    }
}

#[component]
fn tinted(#[prop(reactive)] shade: Option<Prop<Color>>) -> Div {
    let block = div().size(10.0).flex_none();
    match shade {
        Some(shade) => block.test_id("tinted").bg(move || shade.get()),
        None => block,
    }
}

#[component]
fn owned(#[prop(into)] children: String) -> Div {
    div().test_id(children)
}

#[component]
struct Gauge {
    name: String,
    level: Prop<f32>,
    #[prop(default = Prop::Static(1.0))]
    scale: Prop<f32>,
    #[prop(default = 10.0)]
    thickness: f32,
    #[prop(flag)]
    doubled: bool,
    #[prop(manual = f32::MAX)]
    limit: f32,
    note: Option<String>,
    leading: Option<AnyView>,
    #[prop(default)]
    on_click: Callback,
    style: StyleDelta,
}

impl Gauge {
    fn at_most(mut self, limit: f32) -> Self {
        self.limit = limit.max(0.0);
        self
    }
}

impl View for Gauge {
    fn build(self, cx: &mut BuildCx<'_>) {
        let (level, scale, limit, on_click) = (self.level, self.scale, self.limit, self.on_click);
        let factor = if self.doubled { 2.0 } else { 1.0 };
        let root = div()
            .flex_none()
            .test_id(self.name)
            .w(move || (level.get() * scale.get() * factor).min(limit))
            .h(self.thickness)
            .on_click(move |_| on_click.call())
            .child(self.note.map(|note| div().test_id(note)))
            .child(self.leading);
        self.style.apply(root).build(cx);
    }
}

#[component]
struct Measured<T: Fn() -> f32 + 'static> {
    side: T,
    #[prop(flag)]
    doubled: bool,
}

impl<T: Fn() -> f32 + 'static> View for Measured<T> {
    fn build(self, cx: &mut BuildCx<'_>) {
        let side = (self.side)() * if self.doubled { 2.0 } else { 1.0 };
        bar(side, 10.0).build(cx);
    }
}

#[component]
struct Repeated {
    times: usize,
    children: Rc<dyn Fn(usize) -> AnyView>,
    #[prop(default = Rc::new(|side| side))]
    grow: Rc<dyn Fn(f32) -> f32>,
    footer: Option<Box<dyn FnOnce() -> AnyView>>,
}

impl View for Repeated {
    fn build(self, cx: &mut BuildCx<'_>) {
        let height = (self.grow)(10.0);
        div()
            .flex()
            .test_id("grown")
            .h(height)
            .children((0..self.times).map(|index| (self.children)(index)))
            .child(self.footer.map(|footer| footer()))
            .build(cx);
    }
}
