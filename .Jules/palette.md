## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.

## 2023-10-27 - Dioxus Semantic HTML Tags for Interactive Elements
**Learning:** Using interactive `svg` elements for click events in Dioxus creates accessibility issues as they lack native roles, tab-index, and screen reader announcements.
**Action:** Always wrap interactive icons or SVGs in a semantic `<button>` tag and add appropriate `aria_label` and `aria_expanded` (in `snake_case` in Dioxus) for accessible components.
