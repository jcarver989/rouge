use rouge_core::access::Role as AccessRole;
use rouge_core::testing::{TestResult, counter};
use rouge_core::view;
use rouge_core::{
    ClipboardMedia, Color, ImageData, ImageSource, InlineImage, MemoryClipboard, Point, Styled,
    View, div, show,
};
use rouge_markdown::{MentionSyntax, RichText};
use rouge_reactive::{Signal, memo, signal};
#[cfg(all(feature = "syntax", feature = "all-languages"))]
use rouge_theme::{Rgba, UiPalette};
use rouge_widgets::testing::component_test;
use rouge_widgets::tokens::MotionScale;
use rouge_widgets::{
    ComposerDraft, ComposerMessage, CustomEmoji, Material, PickerItem, Trigger, composer,
};
use std::ops::Range;

#[rouge_core::test]
fn a_composer_sends_on_enter_or_its_button_and_turns_into_stop_while_busy() -> TestResult {
    let (draft, busy, sent) = (
        ComposerDraft::new(RichText::new()),
        signal(false),
        signal(Vec::new()),
    );
    let (stops, stop) = counter();
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        view! {
            <div p=10.0 pt=60.0>
                <composer draft=draft test_id="composer" placeholder="Message #design-system" busy=busy
                     on_send={recorder(sent)}
                     on_stop=stop w=360.0/>
            </div>
        }
    });
    ui.click_on("composer-send")?;
    assert!(sent.get().is_empty(), "an empty draft is not sent");
    ui.click_on("composer-input")?;
    ui.type_text("  quiet piano ");
    ui.press("enter");
    assert_eq!(sent.get(), ["quiet piano"], "enter sends the trimmed draft");
    assert_eq!(draft.markdown(), "", "and clears it");
    ui.type_text("more");
    ui.click_on("composer-send")?;
    assert_eq!(sent.get().len(), 2);
    assert_eq!(
        ui.compositor_frames(1.0)?,
        0,
        "an idle composer draws nothing"
    );
    busy.set(true);
    ui.run_until_idle()?;
    assert!(
        ui.bounds_of("composer-stop").is_some() && ui.bounds_of("composer-send").is_none(),
        "busy swaps send for stop"
    );
    ui.click_on("composer-input")?;
    ui.type_text("again");
    ui.press("enter");
    assert_eq!(sent.get().len(), 2, "nothing is sent while busy");
    assert_eq!(draft.markdown(), "again", "and the draft is kept");
    ui.click_on("composer-stop")?;
    assert_eq!(stops.get(), 1, "clicking stop fires on_stop");
    busy.set(false);
    ui.run_until_idle()?;
    assert!(ui.bounds_of("composer-stop").is_none());
    ui.click_on("composer-input")?;
    ui.press("enter");
    assert_eq!(sent.get().len(), 3);
    Ok(())
}

#[rouge_core::test]
fn a_composer_sends_attachments_without_text_waits_while_blocked_and_hands_over_pasted_media()
-> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let (attached, blocked) = (signal(true), signal(true));
    let (sent, pasted) = (signal(Vec::new()), signal(None));
    let clipboard = MemoryClipboard::new();
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        view! {
            <div p=10.0 pt=60.0>
                <composer draft=draft test_id="composer" attached=attached blocked=blocked
                     on_send={recorder(sent)} on_paste={move |media| pasted.set(Some(media))} w=360.0/>
            </div>
        }
    });
    ui.set_clipboard(clipboard.clone());
    ui.click_on("composer-input")?;
    ui.press("enter");
    assert!(sent.get().is_empty(), "a blocked composer does not send");
    blocked.set(false);
    ui.press("enter");
    assert_eq!(sent.get(), [""], "attachments send without text");
    let media = ClipboardMedia::Png(vec![1, 2, 3]);
    clipboard.set_media(None, media.clone());
    ui.press("cmd-v");
    ui.run_until_idle()?;
    assert_eq!(pasted.get(), Some(media));
    Ok(())
}

#[rouge_core::test]
fn newer_emoji_can_be_pasted_but_are_not_suggested() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let sent = signal(Vec::new());
    let mut ui = component_test().size(480.0, 400.0).build(move || {
        view! {
            <div pt=300.0>
                <composer draft=draft test_id="composer" completions=[Trigger::emoji()]
                     on_send={recorder(sent)} w=440.0/>
            </div>
        }
    });
    ui.click_on("composer-input")?;
    ui.type_text(":cracking");
    ui.run_until_idle()?;
    assert!(ui.text_bounds("No emoji found").is_some());
    let clipboard = MemoryClipboard::new();
    clipboard.set_text("🫫");
    ui.set_clipboard(clipboard);
    ui.press("escape cmd-a cmd-v");
    ui.run_until_idle()?;
    ui.press("enter");
    assert_eq!(sent.get(), ["🫫"]);
    Ok(())
}

#[rouge_core::test]
fn typing_a_trigger_opens_matching_completions_that_arrows_and_enter_choose_from() -> TestResult {
    let (draft, sent) = (
        ComposerDraft::new(RichText::new()),
        signal(Vec::<String>::new()),
    );
    let mut ui = component_test().size(480.0, 400.0).build(move || {
        let people = Trigger::new('@', || {
            ["Priya Nair", "Tom Lindqvist", "Maya Okafor"]
                .map(|name| PickerItem::new(format!("@{name}"), name))
                .into()
        });
        view! {
            <div p=10.0 pt=300.0>
                <composer draft=draft test_id="composer" completions=[people, Trigger::emoji()]
                     on_send={recorder(sent)} w=440.0/>
            </div>
        }
    });
    ui.click_on("composer-input")?;
    ui.type_text("ping @");
    ui.run_until_idle()?;
    let menu = ui.rect_of("composer-completions")?;
    assert!(
        menu.max().y <= ui.rect_of("composer")?.origin.y,
        "the menu pops above the composer"
    );
    for name in ["Priya Nair", "Tom Lindqvist", "Maya Okafor"] {
        assert!(ui.text_bounds(name).is_some(), "{name} is offered");
    }
    ui.type_text("ma");
    ui.run_until_idle()?;
    assert!(ui.text_bounds("Maya Okafor").is_some());
    assert!(
        ui.text_bounds("Tom Lindqvist").is_none(),
        "it filters as you type"
    );
    ui.press("enter");
    ui.run_until_idle()?;
    assert_eq!(
        draft.markdown(),
        "ping @Maya Okafor ",
        "enter accepts instead of sending"
    );
    assert_eq!(sent.get(), Vec::<String>::new());
    assert!(
        ui.bounds_of("composer-completions").is_none(),
        "and closes the menu"
    );
    ui.type_text("@");
    ui.run_until_idle()?;
    ui.press("down");
    ui.press("tab");
    ui.run_until_idle()?;
    assert_eq!(
        draft.markdown(),
        "ping @Maya Okafor @Tom Lindqvist ",
        "arrows move and tab accepts"
    );
    ui.type_text(":tad");
    ui.run_until_idle()?;
    ui.press("escape");
    ui.run_until_idle()?;
    assert!(
        ui.bounds_of("composer-completions").is_none(),
        "escape dismisses the menu"
    );
    ui.type_text("a");
    ui.run_until_idle()?;
    assert!(
        ui.bounds_of("composer-completions").is_none(),
        "and it stays away for that word"
    );
    ui.type_text(" :ta");
    ui.run_until_idle()?;
    ui.press("enter");
    ui.type_text("@ma");
    ui.run_until_idle()?;
    ui.press("enter");
    assert!(draft.markdown().ends_with("🎉 @Maya Okafor "));
    ui.press("enter");
    assert_eq!(sent.get().len(), 1);
    Ok(())
}

#[rouge_core::test]
fn the_formatting_toolbar_opens_on_demand_and_formats_the_selection() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test().size(480.0, 200.0).build(move || {
        view! {
            <div p=10.0>
                <composer draft=draft toolbar test_id="composer" w=440.0/>
            </div>
        }
    });
    ui.run_until_idle()?;
    assert!(
        ui.bounds_of("composer-tool-bold").is_none(),
        "formatting stays out of the way until asked for"
    );
    ui.click_on("composer-format")?;
    ui.run_until_idle()?;
    ui.click_on("composer-input")?;
    ui.type_text("ship it");
    ui.press("shift-left shift-left");
    ui.click_on("composer-tool-bold")?;
    assert_eq!(draft.markdown(), "ship **it**");
    assert!(
        ui.text_bounds("ship **it**").is_none(),
        "the field shows formatting, not markdown"
    );
    ui.click_on("composer-tool-quote")?;
    assert_eq!(draft.markdown(), "> ship **it**");
    ui.click_on("composer-tool-bold")?;
    assert_eq!(
        draft.markdown(),
        "> ship it",
        "a second click takes the style off"
    );
    ui.access_node(AccessRole::Button, "Strikethrough")?;
    Ok(())
}

#[rouge_core::test]
fn pasted_headings_step_down_in_size_in_the_composer() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test()
        .size(480.0, 320.0)
        .build(move || bare_composer(draft));
    let clipboard = MemoryClipboard::new();
    clipboard.set_text("# Title\n## Section\n### Detail");
    ui.set_clipboard(clipboard);
    ui.click_on("composer-input")?;
    ui.press("cmd-v");
    ui.run_until_idle()?;
    let title = ui.text_bounds("Title").ok_or("title")?.size.height;
    let section = ui.text_bounds("Section").ok_or("section")?.size.height;
    let detail = ui.text_bounds("Detail").ok_or("detail")?.size.height;
    assert!(
        title > section && section > detail,
        "{title} {section} {detail}"
    );
    Ok(())
}

#[rouge_core::test]
fn pasted_markdown_is_editable_and_sends_as_markdown() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let sent = signal(Vec::<String>::new());
    let mut ui = component_test().size(480.0, 400.0).build(move || {
        view! { <composer draft=draft test_id="composer" w=440.0 on_send={recorder(sent)}/> }
    });
    let clipboard = MemoryClipboard::new();
    let source = "## Release\n\n- **Ready** and _tested_\n- ~~later~~ `now`\n\n> [notes](https://example.com)\n\n```rust\nlet n = 1;\n```";
    clipboard.set_text(source);
    ui.set_clipboard(clipboard);
    ui.click_on("composer-input")?;
    ui.press("cmd-v");
    ui.run_until_idle()?;
    assert_eq!(draft.markdown(), source);
    assert!(ui.text_bounds("Release").is_some());
    assert!(ui.text_bounds("**Ready**").is_none());
    ui.press("enter");
    assert_eq!(sent.get(), [source]);
    Ok(())
}

#[rouge_core::test]
fn paste_replaces_the_selection_in_one_undo_and_leaves_code_literal() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test()
        .size(480.0, 300.0)
        .build(move || bare_composer(draft));
    let clipboard = MemoryClipboard::new();
    clipboard.set_text("**new**");
    ui.set_clipboard(clipboard.clone());
    ui.click_on("composer-input")?;
    ui.type_text("the old");
    ui.press("shift-left shift-left shift-left cmd-v");
    assert_eq!(draft.markdown(), "the **new**");
    ui.press("cmd-z");
    assert_eq!(draft.markdown(), "the old");
    clipboard.set_text("- first\n- second");
    ui.press("cmd-a cmd-v");
    assert_eq!(draft.markdown(), "- first\n- second");
    clipboard.set_text("**new**");
    draft.set_markdown("```\nx\n```")?;
    ui.run_until_idle()?;
    ui.press("cmd-v");
    assert_eq!(draft.markdown(), "```\nx**new**\n```");
    Ok(())
}

#[rouge_core::test]
fn typed_markdown_and_shortcuts_become_formatting_that_sends_as_markdown() -> TestResult {
    let (draft, sent) = (
        ComposerDraft::new(RichText::new()),
        signal(Vec::<String>::new()),
    );
    let mut ui = component_test().size(480.0, 200.0).build(move || {
        view! {
            <div p=10.0 pt=40.0>
                <composer draft=draft test_id="composer" w=440.0
                     on_send={recorder(sent)}/>
            </div>
        }
    });
    ui.click_on("composer-input")?;
    ui.type_text("say **hi** to 2*3*4 ");
    assert_eq!(draft.markdown(), "say **hi** to 2\\*3\\*4 ");
    ui.press("cmd-i");
    ui.type_text("now");
    ui.press("cmd-i");
    ui.type_text(" ok");
    assert_eq!(draft.markdown(), "say **hi** to 2\\*3\\*4 _now_ ok");
    ui.press("cmd-z");
    assert_eq!(
        draft.markdown(),
        "say **hi**",
        "undo takes back the last words"
    );
    ui.press("cmd-z");
    assert_eq!(
        draft.markdown(),
        "say \\*\\*hi\\*\\*",
        "and then the conversion, leaving the typed markdown"
    );
    ui.press("enter");
    assert_eq!(sent.get(), ["say \\*\\*hi\\*\\*"]);
    Ok(())
}

#[rouge_core::test]
fn deleting_an_empty_formatted_block_returns_to_plain_text() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test().build(move || bare_composer(draft));
    ui.click_on("composer-input")?;
    for prefix in ["```", "- ", "1. ", "> "] {
        ui.type_text(prefix);
        assert_ne!(draft.markdown(), "");
        ui.press("backspace");
        ui.type_text("plain");
        assert_eq!(draft.markdown(), "plain", "after {prefix:?}");
        ui.press("cmd-a backspace");
    }
    Ok(())
}

#[cfg(all(feature = "syntax", feature = "all-languages"))]
#[rouge_core::test]
fn typed_fence_openers_consume_the_language_instead_of_sending_it() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test()
        .size(460.0, 360.0)
        .build(move || bare_composer(draft));
    ui.click_on("composer-input")?;
    for (tag, key) in [
        ("rust", "enter"),
        ("js", "shift-enter"),
        ("", "shift-enter"),
    ] {
        ui.type_text(&format!("```{tag}"));
        ui.press(key);
        ui.type_text("let n = 1;");
        ui.press("shift-enter");
        ui.type_text("run(n);");
        ui.run_until_idle()?;
        assert_eq!(
            draft.markdown(),
            format!("```{tag}\nlet n = 1;\nrun(n);\n```")
        );
        assert_eq!(ui.bounds_of_all("code-language").len(), 1);
        ui.press("cmd-a delete");
    }
    Ok(())
}

#[cfg(all(feature = "syntax", feature = "all-languages"))]
#[rouge_core::test]
fn the_language_picker_changes_one_whole_fence_and_restores_editing() -> TestResult {
    let original = "```rust\nfirst\nsecond\n```\n\nnext";
    let draft = ComposerDraft::from_markdown(RichText::new(), original)?;
    let mut ui = component_test()
        .size(480.0, 580.0)
        .build(move || bare_composer(draft));
    ui.click_on("composer-input")?;
    ui.press("cmd-end");
    ui.click_on("code-language")?;
    ui.run_until_idle()?;
    ui.type_text("python");
    ui.press("enter");
    ui.run_until_idle()?;
    assert_eq!(draft.markdown(), original.replace("rust", "python"));
    ui.press("cmd-z");
    assert_eq!(draft.markdown(), original);
    ui.run_until_idle()?;
    ui.click_on("code-language")?;
    ui.run_until_idle()?;
    ui.type_text("plain text");
    ui.press("enter");
    ui.run_until_idle()?;
    assert_eq!(draft.markdown(), original.replace("rust", ""));
    Ok(())
}

#[cfg(all(feature = "syntax", feature = "all-languages"))]
#[rouge_core::test]
fn pasted_fences_highlight_multiline_syntax_and_recolor_while_editing() -> TestResult {
    let palette = UiPalette {
        accent_ink: Rgba::new(255, 0, 0, 255),
        ..UiPalette::default()
    };
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test()
        .palette(palette)
        .size(480.0, 400.0)
        .build(move || bare_composer(draft));
    let clipboard = MemoryClipboard::new();
    clipboard.set_text("```rust\n/*\nlet n = 1;\n```");
    ui.set_clipboard(clipboard);
    ui.click_on("composer-input")?;
    ui.press("cmd-v");
    ui.run_until_idle()?;
    let red = |[r, g, b, _]: [u8; 4]| r > 160 && g < 90 && b < 90;
    let line = ui.text_bounds("let n").ok_or("second line")?;
    assert!(!ui.render()?.any(line, red));
    ui.press("up end");
    ui.type_text(" */");
    ui.run_until_idle()?;
    assert!(ui.render()?.any(line, red), "let is now a keyword");
    assert_eq!(draft.markdown(), "```rust\n/* */\nlet n = 1;\n```");
    draft.set_markdown("```\n#!/usr/bin/env python\nreturn False\n```")?;
    ui.run_until_idle()?;
    let plain = ui.text_bounds("return False").ok_or("plain code")?;
    assert!(
        !ui.render()?.any(plain, red),
        "no language inference from a shebang"
    );
    Ok(())
}

#[rouge_core::test]
fn deleting_a_fenced_draft_is_undoable_and_leaves_no_fence() -> TestResult {
    let draft = ComposerDraft::from_markdown(RichText::new(), "```rust\none\ntwo\n```")?;
    let mut ui = component_test().build(move || bare_composer(draft));
    ui.click_on("composer-input")?;
    ui.press("cmd-a delete");
    assert_eq!(draft.markdown(), "");
    ui.press("cmd-z");
    assert_eq!(draft.markdown(), "```rust\none\ntwo\n```");
    Ok(())
}

#[rouge_core::test]
fn backspace_leaves_an_empty_final_code_line_without_erasing_the_previous_line() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test().build(move || bare_composer(draft));
    ui.click_on("composer-input")?;
    ui.type_text("```code");
    ui.press("shift-enter");
    ui.type_text("x");
    ui.press("backspace");
    assert_eq!(draft.markdown(), "```\ncode\n\n```");
    ui.press("backspace");
    ui.type_text("plain");
    assert_eq!(draft.markdown(), "```\ncode\n```\n\nplain");
    Ok(())
}

#[rouge_core::test]
fn a_chosen_mention_is_one_styled_token_that_sends_as_the_hosts_syntax() -> TestResult {
    let rich = RichText::new().mentions(Tokens);
    let (draft, sent) = (ComposerDraft::new(rich), signal(Vec::<String>::new()));
    let mut ui = component_test().size(480.0, 400.0).build(move || {
        let people = Trigger::mentions('@', || {
            [("U1", "Priya Nair"), ("U2", "Maya Okafor")]
                .map(|(id, name)| PickerItem::new(id, name))
                .into()
        });
        view! {
            <div p=10.0 pt=300.0>
                <composer draft=draft test_id="composer" completions=[people]
                     on_send={recorder(sent)} w=440.0/>
            </div>
        }
    });
    ui.click_on("composer-input")?;
    ui.type_text("hi @may");
    ui.run_until_idle()?;
    ui.press("enter");
    ui.run_until_idle()?;
    assert_eq!(draft.markdown(), "hi <@U2> ");
    ui.press("backspace backspace");
    assert_eq!(
        draft.markdown(),
        "hi ",
        "backspace into a mention removes all of it"
    );
    ui.type_text("@pri");
    ui.run_until_idle()?;
    ui.press("tab");
    ui.run_until_idle()?;
    ui.press("enter");
    assert_eq!(sent.get(), ["hi <@U1>"]);
    Ok(())
}

#[rouge_core::test]
fn a_chosen_custom_emoji_is_one_token_that_shows_its_image_and_sends_as_its_shortcode() -> TestResult
{
    let red = ImageData::rgba8(1, 1, vec![255, 0, 0, 255])?;
    let picture = signal(None::<ImageData>);
    let draft = ComposerDraft::new(RichText::new().shortcodes(|name| name == "party-parrot"))
        .inline_image(move |_| picture.get().map(|data| InlineImage::new(data).scale(1.25)));
    let mut ui = component_test().size(480.0, 400.0).clear(Color::WHITE).build(move || {
        let custom = memo(move || {
            vec![CustomEmoji {
                id: "parrot".into(),
                name: "party-parrot".to_owned(),
                image: memo(move || picture.get().map(ImageSource::Data)),
            }]
        });
        view! {
            <div p=10.0 pt=300.0>
                <composer draft=draft test_id="composer" completions={[Trigger::emoji_with(custom, signal(Vec::new()), |_| {})]}
                     w=440.0/>
            </div>
        }
    });
    ui.click_on("composer-input")?;
    ui.type_text("hi :party-p");
    ui.run_until_idle()?;
    picture.set(Some(red));
    ui.run_until_idle()?;
    let row = ui.rect_of(":party-parrot:")?.center().y as u32;
    assert!(ui.first_x([255, 0, 0, 255], row)? < 480);
    ui.click_on(":party-parrot:")?;
    ui.run_until_idle()?;
    assert_eq!(draft.markdown(), "hi :party-parrot: ");
    let row = ui.rect_of("composer-input")?.center().y as u32;
    assert!(ui.first_x([255, 0, 0, 255], row)? < 480);
    ui.press("backspace backspace");
    assert_eq!(draft.markdown(), "hi ");
    ui.type_text(":party-parrot:");
    ui.run_until_idle()?;
    assert_eq!(draft.markdown(), "hi :party-parrot:");
    ui.press("backspace");
    assert_eq!(draft.markdown(), "hi ");
    ui.type_text(":unknown:");
    ui.press("backspace");
    assert_eq!(draft.markdown(), "hi :unknown");
    draft.clear();
    ui.type_text("`try :party-parrot:`");
    assert_eq!(draft.markdown(), "`try :party-parrot:`");
    draft.clear();
    ui.type_text("hi ");
    draft.insert(":party-parrot:");
    assert_eq!(draft.markdown(), "hi :party-parrot:");
    Ok(())
}

#[rouge_core::test]
fn a_draft_loads_from_markdown_and_links_wrap_the_selection() -> TestResult {
    let draft = ComposerDraft::from_markdown(RichText::new(), "- first\n- second")?;
    let mut ui = component_test().size(480.0, 240.0).build(move || {
        view! {
            <div p=10.0 pt=40.0>
                <composer draft=draft test_id="composer" w=440.0/>
            </div>
        }
    });
    ui.run_until_idle()?;
    assert!(ui.text_bounds("first").is_some() && ui.text_bounds("•").is_some());
    ui.click_on("composer-input")?;
    draft.set_markdown("see docs")?;
    ui.run_until_idle()?;
    ui.press("cmd-a");
    ui.press("cmd-k");
    ui.run_until_idle()?;
    ui.type_text("https://example.com");
    ui.press("enter");
    ui.run_until_idle()?;
    assert_eq!(draft.markdown(), "[see docs](https://example.com)");
    Ok(())
}

#[rouge_core::test]
fn a_docked_composer_keeps_its_extras_in_the_bar_and_a_read_only_one_explains_itself() -> TestResult
{
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test().size(400.0, 300.0).build(move || {
        view! {
            <div p=10.0 flex col gap=12.0>
                {composer(draft).material(Material::Foam).placeholder("Reply…").test_id("docked")
                    .leading(view! { <div test_id="attach" size=24.0/> })
                    .leading(view! { <div test_id="also" h=20.0 w=120.0/> })}
                <composer draft=draft read_only="Only admins can post in #releases" test_id="locked"/>
            </div>
        }
    });
    ui.run_until_idle()?;
    let (input, also, attach) = (
        ui.rect_of("docked-input")?,
        ui.rect_of("also")?,
        ui.rect_of("attach")?,
    );
    assert!(
        attach.origin.y >= input.max().y && also.origin.x >= attach.max().x,
        "extras line up in the bar beneath the text"
    );
    let (docked, locked) = (ui.rect_of("docked")?, ui.rect_of("locked")?);
    assert!(
        (docked.size.height - locked.size.height).abs() <= 2.0,
        "a read-only composer is as tall as an idle one: {} and {}",
        docked.size.height,
        locked.size.height
    );
    assert!(
        ui.text_bounds("Only admins can post in #releases")
            .is_some()
    );
    assert!(
        ui.bounds_of("locked-input").is_none(),
        "a read-only composer has no input"
    );
    Ok(())
}

#[rouge_core::test]
fn a_default_composer_waits_for_focus_and_accepts_the_link_shortcut() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test().build(move || bare_composer(draft));
    ui.run_until_idle()?;
    assert!(!ui.has_focus());
    ui.set_focused(false);
    ui.set_focused(true);
    assert!(!ui.has_focus());
    ui.click_on("composer-input")?;
    ui.press("cmd-k");
    ui.run_until_idle()?;
    assert!(ui.bounds_of("composer-link").is_some());
    Ok(())
}

#[rouge_core::test]
fn an_autofocused_composer_takes_the_keyboard_when_it_mounts_with_the_caret_after_the_draft()
-> TestResult {
    let (editing, draft) = (
        signal(false),
        ComposerDraft::from_markdown(RichText::new(), "quiet piano")?,
    );
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        let field = move || {
            view! {
                <div p=10.0>
                    <composer draft=draft autofocus test_id="edit" w=360.0/>
                </div>
            }
        };
        show(move || editing.get(), field)
    });
    editing.set(true);
    ui.run_until_idle()?;
    ui.type_text(" solo");
    assert_eq!(draft.markdown(), "quiet piano solo");
    Ok(())
}

#[rouge_core::test]
fn a_read_only_composer_ignores_autofocus() -> TestResult {
    let draft = ComposerDraft::from_markdown(RichText::new(), "quiet piano")?;
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        view! {
            <div p=10.0>
                <composer draft=draft autofocus read_only="Locked" test_id="locked" w=360.0/>
            </div>
        }
    });
    ui.run_until_idle()?;
    ui.type_text(" solo");
    assert!(ui.bounds_of("locked-input").is_none());
    assert_eq!(draft.markdown(), "quiet piano");
    Ok(())
}

#[rouge_core::test]
fn an_action_replaces_the_send_button_and_enter_still_sends() -> TestResult {
    let (draft, sent) = (ComposerDraft::new(RichText::new()), signal(Vec::new()));
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        view! {
            <div p=10.0>
                <composer draft=draft autofocus on_send={recorder(sent)} test_id="composer" w=360.0
                     action={view! { <div test_id="save" size=24.0/> }}/>
            </div>
        }
    });
    ui.run_until_idle()?;
    assert!(ui.bounds_of("save").is_some());
    assert!(ui.bounds_of("composer-send").is_none());
    ui.type_text("quiet piano");
    ui.press("enter");
    assert_eq!(sent.get(), ["quiet piano"]);
    Ok(())
}

#[rouge_core::test]
fn up_in_an_empty_draft_asks_to_edit_the_last_message() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let (edits, edit) = counter();
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        view! {
            <div p=10.0>
                <composer draft=draft autofocus on_edit_last=edit test_id="composer" w=360.0/>
            </div>
        }
    });
    ui.run_until_idle()?;
    ui.press("shift-up");
    assert_eq!(edits.get(), 0, "a modified up is left to the field");
    ui.press("up");
    assert_eq!(edits.get(), 1);
    Ok(())
}

#[rouge_core::test]
fn up_in_a_draft_with_text_moves_the_caret_instead_of_editing_the_last_message() -> TestResult {
    let draft = ComposerDraft::from_markdown(RichText::new(), "- first\n- second")?;
    let (edits, edit) = counter();
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        view! {
            <div p=10.0>
                <composer draft=draft autofocus on_edit_last=edit test_id="composer" w=360.0/>
            </div>
        }
    });
    ui.run_until_idle()?;
    ui.press("up");
    ui.type_text("!");
    assert_eq!(edits.get(), 0);
    assert_eq!(draft.markdown(), "- first!\n- second");
    Ok(())
}

#[rouge_core::test]
fn a_sent_draft_lifts_off_the_field_and_then_is_gone() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test()
        .size(400.0, 200.0)
        .build(move || bare_composer(draft));
    ui.click_on("composer-input")?;
    ui.type_text("lifting off");
    ui.press("enter");
    assert_eq!(draft.markdown(), "", "the draft clears at once");
    assert!(
        ui.text_bounds("lifting off").is_some(),
        "the sent text lifts off the field"
    );
    ui.run_until_idle()?;
    assert!(
        ui.text_bounds("lifting off").is_none(),
        "and is gone once it has risen"
    );
    Ok(())
}

#[rouge_core::test]
fn without_motion_a_sent_draft_leaves_at_once() -> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        MotionScale::None.provide();
        bare_composer(draft)
    });
    ui.click_on("composer-input")?;
    ui.type_text("lifting off");
    ui.press("enter");
    assert!(ui.text_bounds("lifting off").is_none());
    Ok(())
}

#[rouge_core::test]
fn the_send_button_is_a_ghost_until_there_is_something_to_send_and_stays_lit_while_it_sends()
-> TestResult {
    let draft = ComposerDraft::new(RichText::new());
    let mut ui = component_test()
        .size(400.0, 200.0)
        .build(move || bare_composer(draft));
    ui.run_until_idle()?;
    let send = ui
        .outline()
        .find("composer-send")
        .cloned()
        .ok_or("a send button")?;
    assert!(send.disabled, "an empty draft has nothing to send");
    assert_eq!(send.label.as_deref(), Some("Send"));
    let rim = Point::new(
        send.bounds.center().x + send.bounds.size.width * 0.36,
        send.bounds.center().y,
    );
    let resting = ui.pixel(rim.x as u32, rim.y as u32)?;

    ui.click_on("composer-input")?;
    ui.run_until_idle()?;
    let ghost = ui.pixel(rim.x as u32, rim.y as u32)?;
    assert_ne!(ghost, resting, "focus changes the glass behind the button");

    ui.type_text("hello");
    ui.run_until_idle()?;
    let ready = ui
        .outline()
        .find("composer-send")
        .cloned()
        .ok_or("a send button")?;
    assert!(!ready.disabled);
    let lit = ui.pixel(rim.x as u32, rim.y as u32)?;
    assert_ne!(lit, ghost, "a draft fills the button");

    ui.press("enter");
    ui.advance(0.1);
    assert_eq!(draft.markdown(), "");
    assert_ne!(
        ui.pixel(rim.x as u32, rim.y as u32)?,
        ghost,
        "it stays lit as the message leaves"
    );
    ui.run_until_idle()?;
    assert_eq!(
        ui.pixel(rim.x as u32, rim.y as u32)?,
        ghost,
        "and settles back to a ghost"
    );
    Ok(())
}

#[rouge_core::test]
fn a_busy_composer_without_a_stop_handler_shows_a_stop_button_it_cannot_press() -> TestResult {
    let (draft, busy) = (ComposerDraft::new(RichText::new()), signal(false));
    let mut ui = component_test().size(400.0, 200.0).build(move || {
        view! {
            <div p=10.0 pt=60.0>
                <composer draft=draft test_id="composer" busy=busy w=360.0/>
            </div>
        }
    });
    busy.set(true);
    ui.run_until_idle()?;
    let stop = ui
        .outline()
        .find("composer-stop")
        .cloned()
        .ok_or("a stop button")?;
    assert!(stop.disabled);
    assert_eq!(stop.label.as_deref(), Some("Stop"));
    ui.hover_on("composer-stop")?;
    assert!(
        ui.wait_until(|ui| ui.text_bounds("Stop").is_some()),
        "its tooltip names what it does"
    );
    Ok(())
}

#[rouge_core::test]
fn a_draft_takes_a_whole_document_from_another() -> TestResult {
    let source = ComposerDraft::from_markdown(RichText::new(), "- one\n- **two**")?;
    let copy = ComposerDraft::new(RichText::new());
    let document = source
        .editor()
        .with_untracked(|model| model.document().clone());
    copy.set_document(&document)?;
    assert_eq!(copy.markdown(), source.markdown());
    Ok(())
}

fn recorder(sent: Signal<Vec<String>>) -> impl Fn(ComposerMessage) + 'static {
    move |said: ComposerMessage| sent.update(|sent| sent.push(said.markdown()))
}

#[derive(Debug)]
struct Tokens;

impl MentionSyntax for Tokens {
    fn write(&self, id: &str, _label: &str) -> String {
        format!("<@{id}>")
    }

    fn find(&self, text: &str) -> Option<(Range<usize>, String)> {
        let start = text.find("<@")?;
        let end = start + text[start..].find('>')? + 1;
        Some((start..end, text[start + 2..end - 1].to_owned()))
    }
}

fn bare_composer(draft: ComposerDraft) -> impl View {
    view! {
        <div p=10.0 pt=60.0>
            <composer draft=draft test_id="composer" placeholder="Message" w=360.0/>
        </div>
    }
}
