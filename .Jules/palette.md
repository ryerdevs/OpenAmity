## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.
## 2024-05-18 - Semantic Tags Over SVG for Interactivity
**Learning:** Dioxus components can suffer from poor keyboard accessibility when click events are attached directly to raw `<svg>` elements without keyboard focus indicators or semantic role wrappers.
**Action:** When adding interactivity to icons, always wrap them in semantic `<button>` tags with minimal resets (`border-none bg-transparent p-0`) and add `focus-visible:ring-2` along with proper ARIA attributes to ensure keyboard and screen-reader accessibility.
