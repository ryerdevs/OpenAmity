## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.
## 2026-07-31 - Native Keyboard Accessibility for Icons
**Learning:** Found an accessibility anti-pattern in Dioxus where an interactive SVG was used as a clickable element without a semantic button wrapper, causing screen reader and keyboard navigation issues.
**Action:** Replaced interactive SVGs with a semantic `<button>` tag and added `aria_label` and `aria_expanded` to improve accessibility.
