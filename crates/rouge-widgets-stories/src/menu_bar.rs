use rouge::core::{
    Chord, Key, Mask, Menu, MenuItem, Modifiers, Role, Styled, View, div, text, view,
};
use rouge::reactive::{Callback, Signal, signal};
use rouge::widgets::tokens::{Radius, Space};
use rouge::widgets::{UiStyles, menu_bar, text_input};
use rouge_stories::{Controls, Stories};

const WIDTH: f32 = 640.0;
const HEIGHT: f32 = 320.0;
const RECENT: [&str; 3] = ["notes.md", "roadmap.md", "budget.csv"];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Navigation/Menu bar", playground)
        .desktop_only()
}

fn playground(controls: Controls) -> impl View {
    let chosen = controls.action("choose");
    let last = signal("Nothing chosen yet".to_owned());
    let draft = signal("Select this text, then use the Edit menu.".to_owned());
    window(
        menus(last, chosen),
        view! {
            <div flex col gap=Space::X3 p=Space::X6>
                <text body secondary test_id="last">{move || last.get()}</text>
                <text_input value=draft access_label="Draft"/>
            </div>
        },
    )
}

fn window(menus: Vec<Menu>, content: impl View) -> impl View {
    view! {
        <div relative w_full max_w=WIDTH h=HEIGHT>
            <div flex col size_full rounded=Radius::Floating overflow_hidden mask=Mask::shape() bg=Role::Canvas>
                {menu_bar(menus).border_b(1.0).border_color(Role::BorderSubtle)}
                {content}
            </div>
            <div absolute inset=0.0 pass_through rounded=Radius::Floating border=1.0 border_color=Role::Border/>
        </div>
    }
}

fn menus(last: Signal<String>, chosen: Callback) -> Vec<Menu> {
    let pick = move |title: &str| {
        let title = title.to_owned();
        move || {
            last.set(title.clone());
            chosen.call();
        }
    };
    let command = |key: &str| Chord::new(Key::character(key), Modifiers::COMMAND);
    let recent = RECENT
        .iter()
        .map(|name| MenuItem::callback(*name, pick(&format!("Open {name}"))))
        .collect();
    vec![
        Menu::new(
            "File",
            vec![
                MenuItem::callback("New", pick("New")).shortcut(command("n")),
                MenuItem::callback("Open…", pick("Open…")).shortcut(command("o")),
                MenuItem::Submenu(Menu::new("Recent", recent)),
                MenuItem::Separator,
                MenuItem::callback("Delete", pick("Delete")).destructive(),
            ],
        ),
        Menu::edit(),
        Menu::new(
            "View",
            vec![
                MenuItem::label("Appearance"),
                MenuItem::callback("Show sidebar", pick("Show sidebar")),
                MenuItem::callback("Zoom in", pick("Zoom in")).shortcut(command("=")),
            ],
        ),
    ]
}
