# 4. Git flow with protected main and develop

- Status: accepted
- Date: 2026-12-18

## Decision

`develop` is the default branch. Stories go through `feature/<issue>-<slug>` branches (or `claude/...` for Claude sessions), squash-merged into `develop` with a Conventional Commits title. Releases go through `release/<x.y.z>` and fixes through `hotfix/<x.y.z>`, merged into `main` with a merge commit, tagged, then merged back into `develop`. `main` and `develop` require a pull request and green checks.
