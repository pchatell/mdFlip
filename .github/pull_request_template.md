## What

<!-- One story or tech task per PR. -->
Closes #

## Definition of Done

- [ ] The feature file is synced from the issue (`cargo xtask features sync <issue>`) and each scenario has a layer tag
- [ ] Every scenario of the story passes in its runner (acceptance gate green)
- [ ] Unit tests cover the new domain and application code
- [ ] Architecture rules hold (`cargo xtask arch`, dependency-cruiser)
- [ ] Performance budgets hold (startup bundle, timings)
- [ ] An ADR is added in `docs/adr/` if an architecture decision was made

## Notes for review

<!-- Anything the reviewer should look at first. -->
