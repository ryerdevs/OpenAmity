## 2024-07-25 - ARIA Labels in Dioxus
**Learning:** When using ARIA labels in Dioxus macros (`rsx!`), the attribute should be specified using snake_case `aria_label` rather than a string literal `"aria-label"`. This integrates natively with Dioxus's HTML attributes.
**Action:** Always use `aria_label` for ARIA attributes in `rsx!`.
