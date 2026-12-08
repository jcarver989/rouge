# Aptos · Stillwater

Open `aptos-water-gallery.html` at the repository root. The field guide is a standalone, offline HTML document. Its five chapters cover foundations, materials, components, conversation patterns and a working Astra workspace. The original `chat-app-astra.html` is not modified.

## Apply the kit

Use `aptos.css` for semantic colors, compact geometry, materials and basic controls. Use `water.js` only when contact feedback is needed. These two files can also be saved from **Foundations** in the gallery.

```html
<html lang="en" data-theme="nisene" data-mode="light">
<link rel="stylesheet" href="aptos.css">
<script src="water.js" defer></script>
<section data-material="sea-glass">
  <button class="apt-btn" data-kind="primary" id="send">Send</button>
</section>
```

Use `data-theme="rio"` for the coastal palette and `data-mode="dark"` for either dark appearance. Set `data-solids="true"` on the root for opaque surfaces. `prefers-reduced-transparency` is honored where supported. `aptos.css` falls back to system fonts when Studio is not installed; the standalone gallery and Astra embed their licensed UI font.

Update application state on activation, not at the end of an animation. For a button using the kit, the optional helper places a temporary canvas **inside the control**, below its label, with native keyboard activation centered:

```js
send.addEventListener('click', event => {
  const r = send.getBoundingClientRect();
  AptosWater.press(send, event.detail ? event.clientX - r.left : r.width / 2,
    event.detail ? event.clientY - r.top : r.height / 2);
});
```

The helper uses the CSS `--apt-settle` duration (320 ms), replaces any in-flight press on that element, and skips motion under the OS setting or the root `no-motion` / `reduce-motion` class. Use `.apt-btn`, or an isolated, relatively positioned host with clipped overflow and a role-appropriate radius.

## Relation to Rouge

The web kit is a design reference, **not** a new Rust theme or a replacement for the native renderer. The guide uses Rouge's semantic-role approach (`crates/rouge-theme/src/palette.rs`), 4 px grid and 4/8/12 px radii (`crates/rouge-widgets/src/tokens.rs`). The component inventory was drawn from `rouge-widgets` and its stories, including input, selection, navigation, feedback, disclosure, layout, transcript and composer patterns.

| Aptos finish | Nearest Rouge `Material` | Use |
|---|---|---|
| Bedrock | Surface | Opaque reading plane |
| Silt | GlassControl | Dense, lightly veiled control |
| Sea glass | Glass | Frosted menus and floating composer |
| Dew lens | Lens | Small moving grip or selection |
| Tidal film | Clear | Near-clear inspection surface |
| Mineral | Pigment | High-emphasis action |
| Bare | Bare | Content in the parent surface |

The mappings describe intent, not identical optical parameters. Transparency falls back to an opaque plane. Gold/blue/green are never the only signals for state: selections have a rail, underline, icon, position or explicit label.

## Refresh the standalone guide

The guide-specific markup, styles and interactions live in `aptos-water-gallery.html`. `python web/aptos/build.py` refreshes three named embedded assets: the canonical CSS kit, the water helper, and an Astra document built from the original mockup plus the kit and `astra.css`. It requires only Python's standard library and is idempotent. The preview loads on first opening **Astra**. Choose **Save standalone app** there to export it separately.
