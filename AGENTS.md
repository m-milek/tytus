# AGENTS.md

## Project

- `tytus-server/`: Rust (edition 2024).
- `tytus-ui/`: React 19 + TypeScript, Vite, TanStack Router (file-based), IBM Carbon, pnpm.

Checks (CI runs the `--check` variants, see `.github/workflows/ci.yml`):

```bash
(cd tytus-server && cargo fmt && cargo clippy --all-targets && cargo test)
(cd tytus-ui && pnpm format && pnpm lint && pnpm build)
```

`pnpm format` may touch the generated `src/routeTree.gen.ts`. Revert that file if it does.

## Docs

Read these before you start an issue:

- `docs/design.md`: design decisions
- `docs/glossary.md`: terms
- `docs/security.md`: security model

A PR that changes a design decision updates `docs/` in the same PR.

## Writing

These rules apply to docs, the README, issues, PRs and commit messages.

- Write Simplified Technical English (ASD-STE100): active voice, simple present tense, short sentences, one topic for each paragraph.
- Use bullet points for lists of facts.
- Write only what is decided. Do not add placeholders, examples, or sections for things that do not exist.
- Do not state the obvious.
- Do not use AI style: no em dashes, arrows in prose, bold labels at the start of list items, "not X but Y", "rather than", padded lists of three, or words like crucial, robust, seamless, leverage and ensure.
- Use sentence case for headings and straight quotes.
- PR descriptions: the reviewer reads the diff. Do not list changed files or write "docs only". Write what the diff does not show: new decisions, trade-offs and what to check.

## Workflow: 

1. **Issue first.** Each task has a GitHub issue. If none exists, create one with the `create-issue`
   skill. Never write an issue description without user input. For trivial fixes (typo, one-line config), ask whether an issue is needed.
   Each new issue has blocked-by links to the issues that it depends on.
2. **One branch per issue**, from an up-to-date `main`: `<issue-number>-<issue-title>`, e.g. `12-login-endpoint`.
   Always create it with `gh issue develop <issue-number> --name <branch> --base main --checkout`, so the
   branch is linked to the issue. Never use `git switch -c` for a new issue branch.
   Assign the issue to the user with `gh issue edit <issue-number> --add-assignee @me`. Start only issues
   that have no open blocking issues.
3. **Work in small chunks** 
4. **Commit on "ok".** Never commit without approval.
5. **Commit format:** `git commit -m "<issue-number>: <what>"`. Use the imperative mood. Keep the message short.
6. **Push on a separate "ok"**, given on `git log --oneline origin/main..HEAD`. On the first push, open a PR
   with `gh pr create`: what and why, how it was tested, `Closes #<issue>`. Later pushes update that PR. 
7. **Review:** the PR needs approval from the other developer. Review fixes and CI failures go back to step 3
   as new small commits. Only rebase. Reply to or resolve
   review threads only when asked.

Never: commit or push to `main`, force-push, rewrite pushed history, merge or approve PRs, or commit secrets
or build output.

## Code

- DRY, KISS
- Do not add comments that repeat what the code says.
- Server layout: `app/` builds the router and `AppState`, `platform/` holds shared code (config, db, crypto, sessions, auth, HTTP errors), and `features/<name>/` holds one feature. A feature has `controller.rs` (HTTP only, with its request bodies), `service.rs` (logic), `repository.rs` (SQL), `model.rs` and `error.rs` (its error types). A service returns its own error type. Tests longer than the code go in `<module>/tests.rs`. A `mod.rs` only declares modules and re-exports. Only `platform/http_error.rs` maps errors to HTTP status codes.
- Give variables and functions names that say what they hold or do: `argon2_permit`, not `permit`; `find_own_record`, not `own`. Short names are only for closure parameters that live for one expression.

### UI

- UI layout: `app/` holds the entry and the router, `components/` the shared components, `lib/` the API client, and `features/<name>/` one feature with `<name>-api.ts`, `schema.ts` (Zod), `components/`, `forms/`, `pages/` and `lib/`.
- Put styles in a `.scss` file next to the component that uses them. `src/styles.scss` holds only global styles and the theme.
- Route files stay thin. Never edit `src/routeTree.gen.ts`, because it is generated.
- Use Carbon (`@carbon/react`, Sass tokens) instead of custom styling or hardcoded values. No Tailwind or
  other CSS frameworks, because they conflict with Carbon.
- For Carbon questions, use the `carbon-builder` skill and the `carbon-mcp` server (`.mcp.json`). Don't guess
  the API.
