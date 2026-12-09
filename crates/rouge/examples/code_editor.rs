use rouge::AppError;
use rouge::core::editor::{AutoIndent, Document, EditError, Editor, ReplicaId, Selection, ViewId};
use rouge::prelude::*;
use rouge::syntax::{FontStyle, SyntaxStyle, SyntaxTheme};
use rouge::widgets::tokens::{HAIRLINE, Space};
use rouge::widgets::{UiStyles, code_editor, document_highlights};
use thiserror::Error;

#[derive(Debug, Error)]
enum ExampleError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error(transparent)]
    Edit(#[from] EditError),
}

fn main() -> Result<(), ExampleError> {
    let document = Document::source(ReplicaId::new(1), include_str!("code_editor.rs"));
    let mut editor = Editor::new(document).with_filter(AutoIndent);
    let view = editor.attach(Selection::caret(0))?;
    let options = WindowOptions::default()
        .title("Rouge • Code Editor")
        .size(1000.0, 680.0);
    App::new()
        .window(options, move || playground(editor, view))
        .run()?;
    Ok(())
}

fn playground(editor: Editor, view: ViewId) -> impl View {
    Theme::provide(UiPalette::dark());
    let editor = signal(editor);
    let highlights = document_highlights(editor, "rust");
    let buffer = code_editor((editor, view))
        .highlights(highlights)
        .syntax(syntax_theme())
        .flex_1()
        .min_h(0.0);
    view! {
        <div size_full flex col bg=Ground::Canvas>
            <div flex flex_none col px=Space::X4 py=Space::X2 bg=Ground::Chrome
                 border_b=HAIRLINE border_color=Ink::BorderSubtle>
                <text primary>"code_editor.rs"</text>
                <text small muted>"Rust scratch buffer · Click to edit. Changes aren't saved."</text>
            </div>
            {buffer}
        </div>
    }
}

fn syntax_theme() -> SyntaxTheme {
    let colors = [
        ("keyword", 0x8cc9a0),
        ("function", 0x6cb4e8),
        ("type", 0xe5a84b),
        ("string", 0x7cc65a),
        ("number", 0xf0766a),
        ("comment", 0x909090),
    ];
    let captures = colors
        .into_iter()
        .map(|(name, rgb)| {
            (
                name.to_owned(),
                SyntaxStyle {
                    foreground: Rgba::rgb(rgb),
                    font_style: FontStyle::default(),
                },
            )
        })
        .collect();
    SyntaxTheme::new(&captures)
}
