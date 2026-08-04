## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.

## 2024-08-04 - Layout regressions with button reset
**Learning:** Converting `div` elements to `<button>` tags for accessibility can cause severe layout regressions if layout-altering Tailwind classes (like `block w-full text-left`) are used as resets. This can break absolute positioning of child elements (like active indicators) and icon centering.
**Action:** Apply strictly minimal reset classes (e.g., `border-none bg-transparent p-0`) and ensure keyboard accessibility using `focus-visible:ring-2` instead of `outline-none` to maintain the original layout geometry.
