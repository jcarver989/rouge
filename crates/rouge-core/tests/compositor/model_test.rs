use rouge_core::testing::TestResult;
use rouge_core::{Keyframes, LayerId, LayerModel, LayerProp, Layers, Point, Size, Spring, Tween};

#[test]
fn a_layer_removed_mid_animation_leaves_nothing_behind_to_wake_for() -> TestResult {
    let (mut layers, mut replica) = (Layers::new(), LayerModel::new());
    let layer = layers.write().create_layer();
    layers
        .write()
        .set_transition(layer, Some(Tween::new(1.0).into()));
    layers
        .write()
        .set_prop(layer, LayerProp::Opacity, 0.0, true);
    layers.write().animate(layer, spin().repeat());
    layers
        .write()
        .set_scroll_extent(layer, Size::new(100.0, 100.0), Size::new(100.0, 1000.0));
    layers.write().scroll_release(layer, Point::new(0.0, 800.0));
    layers.advance(0.25);
    replica.apply(layers.commit().layers);
    assert!(layers.read().is_animating());
    assert_eq!(replica.settles_at(), Some(f64::INFINITY), "the spin loops");

    layers.write().remove_layer(layer);
    replica.apply(layers.commit().layers);
    assert!(!layers.read().is_animating());
    assert_eq!(layers.read().rests_at(), None);
    assert_eq!(replica.settles_at(), None, "nothing is left to animate");
    assert_eq!(replica.next_change(0.25), None);
    assert_eq!(replica.layer_count(), 0);
    Ok(())
}

#[test]
fn an_interrupted_spring_carries_its_value_and_velocity_to_the_new_target() -> TestResult {
    let mut layers = Layers::new();
    let layer = layers.write().create_layer();
    layers
        .write()
        .set_transition(layer, Some(Spring::smooth().into()));
    layers
        .write()
        .set_prop(layer, LayerProp::TranslateX, 100.0, true);
    layers.advance(0.1);
    let before = x(&layers.read(), layer, 0.1)?;

    layers
        .write()
        .set_prop(layer, LayerProp::TranslateX, 0.0, true);
    let model = layers.read();
    assert_eq!(x(&model, layer, 0.1)?, before, "it does not jump");
    assert!(
        x(&model, layer, 0.11)? > before,
        "it keeps moving toward the old target before turning back"
    );
    assert!(model.rests_at().is_some_and(|end| end > 0.1));
    Ok(())
}

#[test]
fn a_replica_that_never_saw_an_idle_commit_still_drops_finished_keyframes() -> TestResult {
    let (mut layers, mut replica) = (Layers::new(), LayerModel::new());
    let layer = layers.write().create_layer();
    layers.write().animate(layer, spin().duration(0.2));
    replica.apply(layers.commit().layers);
    layers.advance(0.5);
    assert!(
        layers.commit().layers.is_empty(),
        "settling alone sends nothing"
    );

    layers
        .write()
        .set_prop(layer, LayerProp::Rotate, 30.0, false);
    replica.apply(layers.commit().layers);
    let rotate = |model: &LayerModel| model.pose(layer, 0.5).map(|pose| pose.rotate);
    assert_eq!(rotate(&layers.read()), Some(30.0));
    assert_eq!(rotate(&replica), Some(30.0), "the finished spin is gone");
    Ok(())
}

fn x(model: &LayerModel, layer: LayerId, at: f64) -> Result<f32, &'static str> {
    let pose = model.pose(layer, at).ok_or("the layer exists")?;
    Ok(pose.translate.x)
}

fn spin() -> Keyframes {
    Keyframes::new()
        .at(0.0, |pose| pose.rotate(0.0))
        .at(1.0, |pose| pose.rotate(90.0))
}
