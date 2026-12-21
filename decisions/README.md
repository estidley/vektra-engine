# decisions/

Living log for humans and AIs. **This directory is the planning source of truth** after `PLAN.md`.

| File | Role |
| --- | --- |
| [`CURRENT.md`](./CURRENT.md) | Snapshot of locked choices. Read after PLAN. |
| [`CHANGELOG.md`](./CHANGELOG.md) | Dated ADR entries, **newest first**. Append; do not rewrite. |

## Rule

Any meaningful product or tech choice lands here **the same day**, with *context → decision → why → implications*.

1. Read **CURRENT** + the latest changelog entries.
2. After a locked decision: add `### YYYY-MM-DD — title` at the **top** of CHANGELOG.
3. If it changes a snapshot row, edit CURRENT and note supersession in the new entry.
4. Keep entries short. Decisions live here, not in chat.
