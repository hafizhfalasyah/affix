# Delivery: documentation, commit, push

Applies to every task, fix, and direct request that changes a file. The owner never has to ask for it. Work is done only when all three parts are verified. `/save` runs them. If work started without a skill, follow this file and run `/save` at the end.

## Before starting
1. Run `git config core.hooksPath .githooks`. The hooks reject a wrong commit message, a co-author, and a push to `main` before `staging`.
2. Run `git fetch origin` and `git status -sb`. If `origin/main` or `origin/staging` has commits that local `main` lacks, integrate them first (see "Conflicts"). If the tree holds changes you did not make, ask the owner.

Work happens on local `main`. There is no local `staging` branch.

## 1. Documentation
Do this before the commit, so documentation and code land together.

1. List what changed from `git status --short` and `git diff HEAD`: features, commands, routes, configuration, environment variables, schema, folders, dependencies, tests, workflow.
2. Go through every row and fix each document the change affects, not only those named in the task:

| Document | Must match |
|---|---|
| `README.md`, checked every time | Description, features, stack, requirements, setup, configuration, usage, structure, commands |
| `docs/panduan.md` | What the owner installs, configures, types, and clicks |
| `AGENTS.md`, `CLAUDE.md`, `.claude/rules/`, `.claude/skills/` | Layout, commands, conventions, workflow |
| `DESIGN.md`, `PRODUCT.md` | Tokens, components, and patterns in use; product scope |
| `docs/tasks/` not yet done | Names, files, and assumptions the change made wrong |
| `docs/workflow/` | Progress, decisions, and session notes that still hold |
| `.env.example`, `.github/workflows/` | Variable names, commands, branches, versions |

3. For every name that was renamed, moved, or removed, run `git grep` over the whole repository. No document may still describe the old state.
4. Correct the wrong statement itself. Do not leave it and add a note beside it. Keep information that is still valid. Two documents never contradict each other.
5. Write only what the code proves. Check that each command, path, and variable you mention exists.
6. `docs/spec/` is frozen. If the implementation must differ from it, add a Proposed decision, stop, and ask.

## 2. Commit
1. Review every file in `git status --short` and the full diff. Leave out secrets, `.env`, local configuration, temporary files, screenshots, files from `storage/app` or `backup`, and unrelated or accidental changes.
2. Put related changes, with their tests and documentation, in one commit. Split only when two changes are truly independent. Never make an empty or token commit.
3. Write the message in English: `(type) specific summary in lowercase imperative`, then a blank line and a body that explains what changed and why. Name the task ID in the body.
   - Types: `add`, `update`, `fix`, `remove`, `refactor`, `docs`, `test`, `chore`, `merge`.
   - Example of the format only: `(update) remove channel pending tabs and align delete confirmation modal`.
4. Never add `Co-Authored-By`, "Generated with", or any other attribution, including on merge commits.
5. Verify with `git show --stat HEAD` and `git status --short`: the message, the files, and a clean tree.

Never use `--no-verify`. If a hook refuses, fix the cause.

## 3. Push: `staging`, then `main`
Never reverse, combine, or skip a step. Never force.

1. Run `git fetch origin`. List `git log --oneline HEAD..origin/staging` and `git log --oneline HEAD..origin/main`. A branch that does not exist yet counts as empty. If either lists a commit, go to "Conflicts".
2. Run `git push origin HEAD:refs/heads/staging`.
3. Verify that `git ls-remote origin refs/heads/staging` equals `git rev-parse HEAD`.
4. Wait for CI on that commit: find it with `gh run list --branch staging --commit <full sha>`, then run `gh run watch <id> --exit-status`. If it fails, do not push `main`. Fix the cause, commit, and restart at step 1.
5. Run `git fetch origin` and check `git log --oneline HEAD..origin/main` again. Then run `git push origin HEAD:refs/heads/main`.
6. Verify that `git ls-remote origin` shows the same commit for `staging`, `main`, and local `HEAD`, and that `git status -sb` shows no ahead or behind.

A push command that ran is not proof. Report a push as done only after steps 3 and 6.

## Conflicts
1. Read both sides first: `git log -p HEAD..origin/<branch>`. Identify what each side changed and why.
2. Merge with `git merge origin/<branch> -m "(merge) integrate <what> from <branch>"`. Do not rebase or rewrite pushed commits.
3. Resolve each file by keeping every change that is still needed from both sides. Never take one whole side just to finish.
4. Verify: `git diff --check` finds no markers, `git diff ORIG_HEAD HEAD` and `git diff origin/<branch> HEAD` show nothing important lost, and the full gate passes again.
5. Restart at "3. Push", step 1.

If both sides change the same behavior and the right result is unclear, stop and ask the owner. If the network, sign-in, or a permission blocks a push, report exactly which branch holds which commit.
