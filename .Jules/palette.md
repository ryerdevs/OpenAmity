## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.

## 2024-08-01 - Focus Visible on Semantic Button Conversions
**Learning:** When converting generic structural elements (e.g., `div`) to semantic `<button>` tags using Tailwind in Dioxus, applying `outline-none` breaks keyboard navigation by removing the focus ring.
**Action:** When adding button resets, always pair them with a focus indicator like `focus-visible:ring-2` to ensure proper keyboard accessibility.
