use rouge_core::testing::{RED, TestResult, TestUiBuilder, WHITE};
use rouge_core::{
    Color, Content, LayerId, LayerModel, Layers, Lead, Nested, Placed, Placement, Point, Pose,
    Rect, Size, Styled, Tween, anchor, div, show,
};
use rouge_reactive::signal;
use rouge_render::DrawList;

const WINDOW: Size = Size::new(200.0, 300.0);
const PANEL: Size = Size::new(80.0, 60.0);

#[test]
fn a_follower_rides_its_leaders_fling_in_lockstep_on_the_replica() -> TestResult {
    let (mut layers, scene) = fling_scene();
    let mut replica = LayerModel::new();
    replica.apply(layers.commit().layers);
    for at in [0.0, 0.05, 0.1, 0.2, 0.35, 0.6] {
        let leader = layers
            .read()
            .world_transform(scene.leader, at)
            .ok_or("leader")?
            .apply_rect(&Rect::new(0.0, 0.0, 60.0, 20.0));
        let expected = below(LEADER).origin(leader);
        let follower = |model: &LayerModel| {
            let world = model.world_transform(scene.follower, at)?;
            Some(world.apply_rect(&Rect::new(0.0, 0.0, PANEL.width, PANEL.height)))
        };
        let ui = follower(&layers.read()).ok_or("follower")?;
        assert_eq!(ui.origin, expected, "at {at}");
        assert_eq!(follower(&replica), Some(ui), "the replica agrees at {at}");
    }
    assert!(
        layers.read().is_layer_moving(scene.follower),
        "a follower moves while its leader does"
    );
    Ok(())
}

#[test]
fn a_link_that_leads_into_its_own_subtree_stays_finite() -> TestResult {
    let mut layers = Layers::new();
    let [root, follower, child] = [(); 3].map(|()| layers.write().create_layer());
    layers.write().set_root(root);
    layers
        .write()
        .set_frame(root, Rect::new(0.0, 0.0, 200.0, 300.0));
    layers
        .write()
        .set_frame(follower, Rect::new(0.0, 0.0, 80.0, 60.0));
    layers
        .write()
        .set_frame(child, Rect::new(10.0, 10.0, 20.0, 20.0));
    nest(&mut layers, root, &[follower]);
    nest(&mut layers, follower, &[child]);
    let lead = Lead::Layer(child, Rect::new(0.0, 0.0, 20.0, 20.0));
    let link = below(Rect::new(10.0, 10.0, 20.0, 20.0)).link();
    layers.write().set_link(follower, Some((lead, link)), false);
    let world = layers
        .read()
        .world_transform(follower, 0.0)
        .ok_or("follower")?;
    assert!(world.tx.is_finite() && world.ty.is_finite());
    Ok(())
}

#[rouge_core::test]
fn a_follower_falls_back_to_the_window_while_its_leader_is_hidden_or_removed() -> TestResult {
    let (shown, mounted, leader) = (signal(true), signal(true), anchor());
    let mut ui = TestUiBuilder::default()
        .size(WINDOW.width, WINDOW.height)
        .build(move || {
            let target = show(
                move || mounted.get(),
                move || {
                    div()
                        .absolute()
                        .left(40.0)
                        .top(100.0)
                        .w(60.0)
                        .h(20.0)
                        .anchor(leader)
                        .when(move || !shown.get(), Styled::hidden)
                },
            );
            let follower = div()
                .test_id("follower")
                .absolute()
                .left(0.0)
                .top(0.0)
                .w(PANEL.width)
                .h(PANEL.height)
                .linked(leader, below(TARGET).link());
            div().size_full().child(target).child(follower)
        });
    let beside = Point::new(40.0, 124.0);
    let fallback = below(TARGET).origin(Rect::ZERO);
    assert_eq!(ui.rect_of("follower")?.origin, beside);
    shown.set(false);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("follower")?.origin, fallback, "hidden");
    shown.set(true);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("follower")?.origin, beside, "shown again");
    mounted.set(false);
    ui.advance(0.0);
    assert_eq!(ui.rect_of("follower")?.origin, fallback, "removed");
    mounted.set(true);
    ui.advance(0.0);
    assert_eq!(
        ui.rect_of("follower")?.origin,
        beside,
        "a new element bound to the same anchor leads again"
    );
    Ok(())
}

#[rouge_core::test]
fn an_exiting_follower_fades_where_it_was_even_when_its_leader_goes_with_it() -> TestResult {
    let (open, leader) = (signal(true), anchor());
    let mut ui = TestUiBuilder::default()
        .size(WINDOW.width, WINDOW.height)
        .clear(Color::WHITE)
        .build(move || {
            let target = show(
                move || open.get(),
                move || {
                    div()
                        .absolute()
                        .left(40.0)
                        .top(100.0)
                        .w(60.0)
                        .h(20.0)
                        .layer()
                        .anchor(leader)
                },
            );
            let follower = show(
                move || open.get(),
                move || {
                    div()
                        .absolute()
                        .left(0.0)
                        .top(0.0)
                        .w(PANEL.width)
                        .h(PANEL.height)
                        .bg(Color::RED)
                        .linked(leader, below(TARGET).link())
                },
            )
            .exit(Pose::new().opacity(0.0), Tween::new(1.0));
            div().size_full().child(target).child(follower)
        });
    ui.advance(0.0);
    open.set(false);
    ui.advance(0.5);
    let fading = ui.pixel(70, 150)?;
    assert!(
        fading != WHITE && fading != RED,
        "half faded beside its old leader: {fading:?}"
    );
    assert_eq!(
        ui.pixel(20, 30)?,
        WHITE,
        "nothing jumped to the window origin"
    );
    Ok(())
}

const LEADER: Rect = Rect::new(20.0, 250.0, 60.0, 20.0);
const TARGET: Rect = Rect::new(40.0, 100.0, 60.0, 20.0);

fn below(target: Rect) -> Placed {
    Placement::Below.solve(target, PANEL, WINDOW, 4.0, &[])
}

struct FlingScene {
    leader: LayerId,
    follower: LayerId,
}

fn fling_scene() -> (Layers, FlingScene) {
    let mut layers = Layers::new();
    let [root, scroller, leader, follower] = [(); 4].map(|()| layers.write().create_layer());
    let window = Rect::new(0.0, 0.0, WINDOW.width, WINDOW.height);
    layers.write().set_root(root);
    layers.write().set_frame(root, window);
    layers.write().set_frame(scroller, window);
    layers.write().set_frame(leader, LEADER);
    layers
        .write()
        .set_frame(follower, Rect::new(0.0, 0.0, PANEL.width, PANEL.height));
    nest(&mut layers, root, &[scroller, follower]);
    nest(&mut layers, scroller, &[leader]);
    layers
        .write()
        .set_scroll_extent(scroller, WINDOW, Size::new(WINDOW.width, 2000.0));
    let lead = Lead::Layer(leader, Rect::new(0.0, 0.0, 60.0, 20.0));
    let link = below(LEADER).link();
    layers.write().set_link(follower, Some((lead, link)), false);
    layers
        .write()
        .scroll_release(scroller, Point::new(0.0, 3000.0));
    (layers, FlingScene { leader, follower })
}

fn nest(layers: &mut Layers, parent: LayerId, children: &[LayerId]) {
    let nested = children.iter().map(|&layer| Nested {
        layer,
        clip: None,
        segment: 0,
    });
    layers.set_content(
        parent,
        Content {
            lists: vec![DrawList::new()],
            nested: nested.collect(),
        },
    );
}
