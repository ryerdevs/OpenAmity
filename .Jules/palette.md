## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.
## 2024-07-29 - SVG Icons as Buttons Accessibility
**Learning:** Icon-only buttons implemented directly on `<svg>` tags using `onclick` completely bypass keyboard navigation (Tab) and screen reader focus. Wrapping them in semantic `<button>` tags is required for basic accessibility.
**Action:** When converting interactive SVGs to semantic buttons in Dioxus, remember to move the sizing classes (e.g., `w-6 h-6`) to the wrapper `<button>` and add `w-full h-full` to the inner `<svg>` to maintain exact visual dimensions, while applying native `aria_label` attributes to the button.
