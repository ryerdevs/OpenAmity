# OpenAmity Execution Loop Enforcement

This rule enforces the OpenAmity Loop Protocol on all agents. 
Whenever you are about to write code, design an architecture, or review code, you MUST adhere to the protocol defined in `DOCS/LOOP-PROTOCOL.md`.

## Key Enforcements:
1. **No blind coding:** Complex features require a plan inside `DOCS/plans/` created by Prometheus first.
2. **Evidence-based QA:** Do not claim a task is done just because tests pass. You MUST execute the real surface (e.g. running the UI, CLI, or API) and save the evidence log in `DOCS/evidence/`.
3. **Verification:** For architectural changes, the Oracle agent MUST review the changes before completion.

Read `DOCS/LOOP-PROTOCOL.md` if you are unsure of the exact loop steps (PIN -> RED -> GREEN -> SURFACE -> CLEAN).
