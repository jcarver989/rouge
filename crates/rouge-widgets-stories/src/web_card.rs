use rouge::core::{Styled, View, div, dynamic, text, view};
use rouge::webview::{WebContent, WebPage, web_page};
use rouge::widgets::tokens::{MODAL_WIDTH, Space};
use rouge::widgets::{IconName, web_card};
use rouge_stories::{Controls, Stories};

const PRICING: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
  :root { color-scheme: light dark; --ink: #1c1b18; --soft: #6b675e; --line: #e4e0d6; --page: #faf8f3; --accent: #0f7b54; }
  @media (prefers-color-scheme: dark) { :root { --ink: #f1eee6; --soft: #a39e92; --line: #34312b; --page: #171613; --accent: #54c79a; } }
  body { margin: 0; padding: 48px 56px; background: var(--page); color: var(--ink); font: 16px/1.5 system-ui, sans-serif; }
  h1 { margin: 0 0 4px; font-size: 34px; }
  p { margin: 0 0 28px; color: var(--soft); }
  .plans { display: grid; grid-template-columns: repeat(3, 1fr); gap: 20px; }
  .plan { padding: 24px; border: 1px solid var(--line); border-radius: 14px; }
  .plan.featured { border-color: var(--accent); }
  .price { margin: 8px 0 0; font-size: 40px; font-weight: 650; }
</style>
</head>
<body>
  <h1>Pricing</h1>
  <p>Simple plans that grow with your team.</p>
  <div class="plans">
    <div class="plan"><h2>Starter</h2><div class="price">$0</div></div>
    <div class="plan featured"><h2>Team</h2><div class="price">$24</div></div>
    <div class="plan"><h2>Scale</h2><div class="price">$96</div></div>
  </div>
  <button onclick="window.parent.postMessage('Chose Team', '*')">Choose Team</button>
</body>
</html>"#;

const ICONS: [IconName; 4] = [
    IconName::Globe,
    IconName::FileText,
    IconName::Code,
    IconName::Image,
];

pub(crate) fn stories(stories: Stories) -> Stories {
    stories
        .story("Content/Web card", playground)
        .states(["awake", "footer"])
}

fn playground(controls: Controls) -> impl View {
    let name = controls.text("name", "pricing.html");
    let tag = controls.text("tag", "v3");
    let icon = controls.choice("icon", ICONS, IconName::FileText);
    let awake = controls.bool("awake", false);
    let footer = controls.bool("footer", false);
    let expands = controls.bool("expands elsewhere", false);
    let opens = controls.bool("opens elsewhere", true);
    let (open, expand) = (controls.action("open"), controls.action("expand"));
    let page = pricing();
    let card = dynamic(move || {
        let card = web_card(page, name.get())
            .icon(icon.get())
            .tag(tag)
            .awake(awake)
            .test_id("card");
        let card = if footer.get() {
            card.footer(|| text("Updated 2 minutes ago"))
        } else {
            card
        };
        let card = if opens.get() {
            card.on_open(open)
        } else {
            card
        };
        if expands.get() {
            card.on_expand(expand)
        } else {
            card
        }
    });
    column(card)
}

fn pricing() -> WebPage {
    web_page(WebContent::html(PRICING))
}

fn column(content: impl View) -> impl View {
    view! {
        <div w_full max_w=MODAL_WIDTH p=Space::X4>{content}</div>
    }
}
