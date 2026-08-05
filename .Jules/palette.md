## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.

## 2024-05-18 - Semantic Buttons in Dioxus
**Learning:** Converting generic structural elements (e.g., `svg` or `div`) to semantic `<button>` tags using Tailwind requires strictly minimal reset classes (`border-none bg-transparent p-0`) to avoid visual layout regressions in Dioxus. Interactive elements should not be `svg` or `div` for better accessibility.
**Action:** Always use `<button>` for clickables, apply reset classes when converting, and include `aria_label`, `aria_expanded` (if applicable), and `focus-visible:ring-2` to ensure proper keyboard navigation.
