## 2024-07-26 - Interactive Elements Pattern in Dioxus
**Learning:** Found a pattern where interactive UI elements in Dioxus (e.g., chat area action buttons for attach, gift, emoji) were implemented using `span` or `div` tags with `onclick` handlers, instead of semantic `button` tags. This breaks native keyboard accessibility and screen reader support.
**Action:** Always prefer semantic HTML tags like `<button>` with native attributes like `aria_label` (snake_case in rsx!) and `aria_expanded` over interactive `span` or `svg` elements for click targets.

## 2024-07-28 - ARIA Labels and Button Semantics for Sidebar Actions
**Learning:** In the DM sidebar, interactive elements like the "Nuevo mensaje directo" (+) and user profile actions (Microphone, Settings) were missing proper semantic button tags or localized ARIA labels. Non-interactive headers incorrectly had pointer cursors, creating false affordances.
**Action:** Consistently use `<button>` instead of `<span>` for click targets, remove `cursor-pointer` from non-interactive parent containers, and ensure all icon-only buttons include localized (Spanish) `aria_label` and `title` attributes (e.g., `aria_label: "Ajustes de usuario"`).
