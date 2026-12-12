use crate::fixtures::scenery;
use crate::support::{noted, page, reduced_motion};
use rouge::core::access::Role as AccessRole;
use rouge::core::{
    Div, Ground, Ink, Point, Styled, View, anchor, div, dynamic, focus_handle, pct, show, text,
    view,
};
use rouge::reactive::{signal, untrack};
use rouge::widgets::tokens::{CARD_WIDTH, FLOATING_INSET, HAIRLINE, MENU_WIDTH, Radius, Space};
use rouge::widgets::{
    Aurora, ButtonVariant, Icon, IconName, Material, MaterialExt, Slotted, Stream, UiStyles,
    afloat, button, drained, list_row, poured, rippling, shimmering, skeleton,
};
use rouge_stories::{Controls, Stories};

const SCENERY_HEIGHT: f32 = 112.0;
const PAD_HEIGHT: f32 = 200.0;
const TRIGGER_WIDTH: f32 = 132.0;
const SCENE_BORDER: f32 = 1.0;
const MENU: [(IconName, &str); 7] = [
    (IconName::Plus, "New reading"),
    (IconName::Pencil, "Rename"),
    (IconName::Copy, "Duplicate"),
    (IconName::Eye, "Show on map"),
    (IconName::Download, "Export readings"),
    (IconName::Folder, "Move to"),
    (IconName::Trash, "Delete site"),
];
const READINGS: [(&str, &str); 6] = [
    ("Aptos Creek at the trestle", "8.6 cfs"),
    ("Trout Gulch", "4.2 cfs"),
    ("Valencia Creek", "2.8 cfs"),
    ("Mangels Gulch", "1.1 cfs"),
    ("Five Finger Falls", "0.9 cfs"),
    ("Maple Falls", "0.7 cfs"),
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Foundations/Effects/Bundled", bundled)
        .story("Foundations/Effects/Pour", pour)
        .states(["open"])
        .story("Foundations/Effects/Ripple", ripple)
        .story("Foundations/Effects/Shimmer", shimmer)
        .states(["reduced motion"])
        .story("Foundations/Effects/Aurora", aurora)
        .states(["afloat"])
}

fn shimmer(controls: Controls) -> impl View {
    let width = controls.number("width", CARD_WIDTH, 120.0..=CARD_WIDTH);
    reduced_motion(controls, move || {
        shimmering(view! {
            <div w=width h=SCENERY_HEIGHT rounded=Radius::Panel bg=Ground::SurfaceSelected/>
        })
    })
}

fn aurora(controls: Controls) -> impl View {
    let held = controls.bool("afloat", false);
    let reach = controls.number("reach", 14.0, 4.0..=24.0);
    let light = controls.number("light", 1.0, 0.0..=1.5);
    let ring = controls.number("ring", 1.0, 0.0..=2.0);
    let drift = controls.number("drift", 0.55, 0.0..=2.0);
    let glow = move |border: f32| {
        move || {
            Aurora::new()
                .reach(reach.get())
                .light(light.get())
                .ring(ring.get())
                .border(border)
                .drift(drift.get())
        }
    };
    let floated = move |surface: Div, radius: Radius, border: f32, name: &'static str| {
        let focus = focus_handle();
        let surface = surface
            .w_full()
            .focusable()
            .track_focus(focus)
            .role(AccessRole::TextInput)
            .access_label(name)
            .test_id(name.to_lowercase());
        afloat(surface, radius, glow(border), move || {
            held.get() || focus.is_focused()
        })
    };
    let field = view! {
        <div flex items_center px=Space::X3 h=Space::X8 rounded=Radius::Control bg=Ground::Elevated
             border=HAIRLINE border_color=Ink::Border>
            <text body primary>"Aptos Creek at the trestle"</text>
        </div>
    };
    let composer = view! {
        <div flex col justify_between p=Space::X3 h=Space::X16 material=Material::SeaGlass>
            <text body muted>"Message #creeks"</text>
            <text caption muted>"Sea glass over a picture"</text>
        </div>
    };
    let note = "A focused field floats: a sunlit meniscus catches its edge and casts a quiet caustic onto the page. Typing stirs the water briefly before it settles still.";
    page(noted(Space::X6, note).child(view! {
        <div flex col gap=Space::X4 p=Space::X4 w=CARD_WIDTH max_w={pct(100.0)} rounded=Radius::Panel
             bg=Ground::Canvas border=1.0 border_color=Ink::BorderSubtle>
            {floated(field, Radius::Control, HAIRLINE, "Field")}
            <div relative flex items_end p=Space::X3 h=SCENERY_HEIGHT>
                {scenery()}
                {floated(composer, Radius::Panel, 0.0, "Composer")}
            </div>
        </div>
    }))
}

fn bundled(controls: Controls) -> impl View {
    let press = controls.action("press");
    let effects = reduced_motion(controls, move || {
        let ripple = button("Press me")
            .variant(ButtonVariant::Primary)
            .test_id("ripple")
            .on_click(press);
        let shimmer = view! {
            <div flex col gap=Space::X2 w=CARD_WIDTH max_w={pct(100.0)} test_id="skeleton">
                <skeleton w=Space::X24/>
                <skeleton/>
                <skeleton w={CARD_WIDTH * 0.6}/>
            </div>
        };
        view! {
            <div flex col gap=Space::X6>
                {effect("Ripple", "A ring of water that spreads from the press, on every button unless ripple(false)", ripple)}
                {effect("Shimmer", "The slow swell that crosses a skeleton", shimmer)}
            </div>
        }
    });
    let note = "bundled_effects() adds the ripple, the shimmer and the pour to the warmup, so the first frame that draws one does not stall. With reduced motion the ripple and the shimmer are off.";
    page(noted(Space::X6, note).child(effects))
}

fn ripple(controls: Controls) -> impl View {
    let pressed = controls.action("press");
    let surfaces = reduced_motion(controls, move || {
        let buttons = [
            ("Save survey", "primary", ButtonVariant::Primary),
            ("Export", "secondary", ButtonVariant::Secondary),
            ("Delete site", "destructive", ButtonVariant::Destructive),
            ("Cancel", "ghost", ButtonVariant::Ghost),
        ]
        .map(|(label, id, variant)| {
            button(label)
                .variant(variant)
                .test_id(format!("ripple-{id}"))
                .on_click(pressed)
        });
        let glass = view! {
            <div relative flex items_center justify_center px=Space::X4 h=Space::X8 material=Material::Mist
                 role=AccessRole::Button access_label="Glass control"
                 on_click={move |_| pressed.call()} test_id="ripple-glass">
                <text label primary>"Glass control"</text>
            </div>
        };
        let on_glass = view! {
            <div relative flex items_center justify_center w_full h=Space::X24>
                {scenery()}
                {rippling(glass, Radius::Control)}
            </div>
        };
        let picture = view! {
            <div relative h=PAD_HEIGHT role=AccessRole::Button access_label="Picture"
                 on_click={move |_| pressed.call()} test_id="ripple-picture">
                {scenery()}
            </div>
        };
        let readings = READINGS.map(|(site, flow)| {
            view! {
                <div flex items_center justify_between px=Space::X4 h=Space::X8>
                    <text body primary>{site}</text>
                    <text small secondary>{flow}</text>
                </div>
            }
        });
        let page = view! {
            <div relative flex col justify_center h=PAD_HEIGHT rounded=Radius::Panel bg=Ground::Elevated border=1.0
                 border_color=Ink::BorderSubtle role=AccessRole::Button access_label="Readings"
                 on_click={move |_| pressed.call()} test_id="ripple-page">
                {..readings}
            </div>
        };
        view! {
            <div flex col gap=Space::X6>
                {effect("Controls", "A small ring that is gone in under half a second", view! {
                    <div flex flex_wrap items_center gap=Space::X3>{..buttons}</div>
                })}
                {effect("Glass", "The ring bends what is behind a control you can see through", on_glass)}
                {heading("Large surfaces", "Deeper and slower. Press anywhere on either one")
                    .child(rippling(picture, Radius::Panel))
                    .child(rippling(page, Radius::Panel))}
            </div>
        }
    });
    let note = "A press sends one ring from the pointer. The ring is a wave on water: what is under it bends as it passes, its lit side glints and its far side is shaded. It never leaves the surface that was pressed.";
    page(noted(Space::X6, note).child(surfaces))
}

fn pour(controls: Controls) -> impl View {
    let open = controls.bool("open", false);
    let toggled = controls.action("toggle");
    let (scene, spot, panel) = (anchor(), anchor(), anchor());
    let below = move || {
        let (scene, anchor) = (scene.bounds(), spot.bounds());
        Point::new(
            anchor.origin.x - scene.origin.x - SCENE_BORDER,
            anchor.origin.y + anchor.size.height + Space::X1.px() - scene.origin.y - SCENE_BORDER,
        )
    };
    let menu = move || {
        let items = MENU.map(|(icon, label)| {
            list_row()
                .leading(Icon::new(icon, Ink::Secondary))
                .child(text(label).body().primary())
        });
        let rows = div().flex().col().p(FLOATING_INSET).children(items);
        let source = move || Some((0.0, untrack(|| spot.size().width)));
        poured(
            Stream::SMALL,
            div().material(Material::SeaGlass),
            source,
            rows,
        )
        .anchor(panel)
        .test_id("menu")
    };
    let left = signal(None::<f32>);
    let water = dynamic(move || {
        left.get().map(|height| {
            drained(
                Stream::SMALL,
                div().material(Material::SeaGlass),
                move || left.set(None),
            )
            .h(height)
            .test_id("water")
        })
    });
    let trigger = button("Open a menu")
        .variant(ButtonVariant::Secondary)
        .w(TRIGGER_WIDTH)
        .test_id("trigger")
        .on_click(move || {
            toggled.call();
            let shown = open.get_untracked();
            left.set(shown.then(|| untrack(|| panel.size().height)));
            open.toggle();
        });
    let readings = READINGS.map(|(site, flow)| {
        list_row()
            .trailing(text(flow).small().secondary())
            .child(text(site).body().primary())
    });
    let note = "A menu falls from its trigger as a sheet of clear water that bends what is behind it, then stills and clouds into sea glass. Closing turns it back to water, which lets go of the trigger and falls away. One motion in the compositor runs the water, the glass and the rows.";
    page(noted(Space::X4, note).child(view! {
        <div relative flex col gap=Space::X3 p=Space::X4 rounded=Radius::Panel bg=Ground::Surface border=SCENE_BORDER
             border_color=Ink::BorderSubtle anchor=scene test_id="scene">
            <div flex items_center><div anchor=spot>{trigger}</div></div>
            <div relative h=SCENERY_HEIGHT>{scenery()}</div>
            <div flex col>{..readings}</div>
            <div absolute left={move || below().x} top={move || below().y} w=MENU_WIDTH>
                <show when={move || open.get()} children=menu/>
                {water}
            </div>
        </div>
    }))
}

fn heading(name: &'static str, detail: &'static str) -> Div {
    view! {
        <div flex col gap=Space::X3>
            <div flex col>
                <text title primary>{name}</text>
                <text small muted>{detail}</text>
            </div>
        </div>
    }
}

fn effect(name: &'static str, detail: &'static str, demo: impl View) -> impl View {
    heading(name, detail).child(view! {
        <div flex items_center p=Space::X4 rounded=Radius::Panel bg=Ground::Surface border=1.0
             border_color=Ink::BorderSubtle>
            {demo}
        </div>
    })
}
