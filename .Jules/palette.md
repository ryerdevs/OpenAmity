
## 2024-07-23 - Interactive spans without ARIA labels
**Learning:** Found a pattern in this Dioxus app where interactive `span` tags with `onclick` handlers were used for icons (e.g. attachments, emojis) instead of semantic `button` tags. These lacked any text or `aria_label` attributes, preventing keyboard accessibility and making them invisible or unclear to screen readers.
**Action:** When working on Dioxus apps, always check for interactive elements using `span` or `div` tags and convert them to `button` elements with proper `aria_label` attributes if they are icon-only. Check for aria_expanded on elements that toggle menus.
