<!-- Title: type(scope): #<issue> description -->
## What

<!-- One story or tech task per PR. -->
Closes #

## Definition of Done

- [ ] Every commit is titled `type(scope): #<issue> description` with the trailer `Refs: #<issue>`
- [ ] The feature file is synced from the issue (`cargo xtask features sync <issue>`), each scenario has a layer tag and its `@ac-<issue>.<n>` tag
- [ ] Every scenario of the story passes in its runner (acceptance gate green)
- [ ] Unit tests cover the new domain and application code
- [ ] Architecture rules hold (`cargo xtask arch`, dependency-cruiser)
- [ ] Performance budgets hold (startup bundle, timings)
- [ ] Docs updated (`docs/doc-map.toml`, `cargo xtask docs generate`), or a `Docs: unchanged, <reason>` line below
- [ ] An ADR is added in `docs/adr/` for each decision taken, citing its `type:decision` issue

## Decisions taken

<!-- Choices made without the owner, and why. -->

## Notes for review

<!-- Anything the reviewer should look at first. -->
