## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.
## 2024-07-28 - Interactive SVG Pattern in Dioxus
**Learning:** Found a pattern where interactive SVG elements (e.g., chat area action buttons for toggle members) were implemented directly with `onclick` handlers, breaking keyboard accessibility.
**Action:** Replaced SVG buttons with semantic `<button>` tags wrapping the SVG, applying `aria_label` and `aria_expanded` to the button for screen reader support, and adding `focus-visible` for keyboard navigation.
