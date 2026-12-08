use rouge::core::{Role, Styled, View, div, dynamic, text, view};
use rouge::widgets::tokens::{GROUP_HEIGHT, Hold, Radius, Space};
use rouge::widgets::{
    ButtonVariant, Icon, IconName, Material, MaterialExt, Transient, UiStyles, button, transient,
};
use rouge_stories::{Controls, Stories};

pub(crate) fn stories(stories: Stories) -> Stories {
    stories.story("Overlays/Transient", playground)
}

fn flash(shown: Transient<&'static str>) -> impl View {
    view! {
        <div flex items_center justify_center h=GROUP_HEIGHT>
            {shown.each(|label| view! {
                <div test_id="flash" flex items_center gap=Space::X2 px=Space::X3 py=Space::X1
                     rounded=Radius::Control material=Material::SeaGlass>
                    {Icon::new(IconName::Check, Role::Positive)}
                    <div test_id="flash-label"><text label primary no_wrap>{label}</text></div>
                </div>
            })}
        </div>
    }
}

fn copy_button(
    shown: Transient<&'static str>,
    label: &'static str,
    id: &'static str,
    flashed: &'static str,
) -> impl View {
    button(label)
        .icon(IconName::Copy)
        .variant(ButtonVariant::Secondary)
        .test_id(id)
        .on_click(move || shown.flash(flashed))
}

fn playground(controls: Controls) -> impl View {
    let hold = controls.number("hold", 2.0, 0.5..=5.0);
    dynamic(move || {
        let shown = transient(Hold::seconds(hold.get()));
        shown.flash("Link copied");
        view! {
            <div flex col items_center gap=Space::X3>
                {copy_button(shown, "Copy link", "link", "Link copied")}
                {flash(shown)}
            </div>
        }
    })
}
