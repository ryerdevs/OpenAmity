## 2024-05-19 - ARIA Labels in Dioxus RSX
**Learning:** In Dioxus RSX, attributes with hyphens like `aria-label` must be wrapped in quotes (e.g., `"aria-label": "Text"`). Icon-only buttons often lack these descriptors in early development phases.
**Action:** Always check icon-only buttons for missing ARIA labels and add them using the correct quoted syntax in Dioxus components.
