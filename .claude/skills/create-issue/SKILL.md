---
name: create-issue
description: Create a GitHub issue for this repo. Use whenever the task is to create, open, or propose an issue, or when a task has no issue yet. Gathers the description from the user with questions instead of writing it.
---

# Create an issue

Issue descriptions come from the user, never from the agent. Never write or fill in a description without
user input, and never create the issue before the user has answered.

1. Ask the user for details with `AskUserQuestion`, not free-form chat. Cover what is needed, why, and the
   scope (UI, server, or both). Offer concrete options for each question.
2. Make the **final question** a multi-select (checkbox) list of additional requirements you propose, based
   on the task and the codebase (e.g. tests, docs, error handling, config). The user picks which apply.
3. Build the description only from the user's answers and selected checkboxes. Add nothing else: no
   invented context, filler, or boilerplate. Use the shape of the matching template in
   `.github/ISSUE_TEMPLATE/`: `feature.md` or `bug.md`.
4. Propose the issues that block the new issue, based on the issue references in the description and on
   `docs/design.md`. The user confirms them.
5. Show the title, labels, description and blocking issues. Create the issue with `gh issue create` only
   after the user approves. Use `--label bug` for bugs and an area label for features.
6. Add each blocking issue:
   `gh api -X POST repos/{owner}/{repo}/issues/<new>/dependencies/blocked_by -F issue_id=<id>`, where
   `<id>` is the `id` field from `gh api repos/{owner}/{repo}/issues/<blocking>`, not the issue number.
7. Report the issue URL. Do not create a branch unless asked.
