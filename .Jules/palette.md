## 2026-07-24 - Interactive SVG Accessibility
**Learning:** Found that non-semantic elements like `svg` and `span` were used for interactive actions without accessible labels, causing a lack of context for screen readers and missing keyboard navigation support.
**Action:** Wrapped interactive `svg` elements in `button` tags and replaced interactive `span` tags with `button` tags. Added `aria_label` attributes (in Spanish) and `focus-visible` styles for keyboard navigation in `src/ui/components/chat_area.rs`.
