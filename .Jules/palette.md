## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.
## 2024-07-26 - Button Conversion Layout Regressions
**Learning:** When converting interactive `div` wrappers to semantic `<button>` tags in Dioxus components, adding structural flex or width classes (like `w-full flex justify-center`) to normalize button behavior can break absolute positioning math for child elements (like active indicators).
**Action:** When making structural accessibility updates, only add minimal button reset classes (`border-none bg-transparent p-0 outline-none`) and focus states (`focus-visible:ring-2`) to avoid layout regressions. Avoid adding new flex or sizing constraints unless necessary.
