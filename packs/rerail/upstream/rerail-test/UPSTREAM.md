# Rerail testing and restraint rules: golden evaluation corpus

The `rerail-test-*` rules in `packs/rerail/` (`rules/rerail-test-*.rerail` and
`candidates/rules/rerail-test-*.rerail`) are Rerail's own repository rules rather than ports of an upstream
linter, so this directory has no upstream tool, generator, or `gates.yaml`.

Its test data archive (`test-data.lock`) holds the golden evaluation corpus used to build, red-team, and
re-evaluate all eight `rerail-test-*` rules across engine upgrades (0.2.x, 0.3.0, and 0.4.0). `npm run fixtures:pull -- --pack rerail --tool rerail-test` extracts it under `authored/`. Everything under `authored/` is Rerail's own work (Apache-2.0, the pack's licence), so nothing goes under `licenses/`.

| Under `authored/` | What it is |
| --- | --- |
| candidates.jsonl | The eight `rule-candidate/v1` intent-only candidate definitions with real violating and conforming samples mined from `neralabs/rerail` history (`#667`, `#813`, `#904`, `#974`, `#975`, `#979`, `#1050`, `#1054`, `#1129`, `#1143`, `#1166`, `#1180`, `#1221`, `#1327`, `#1400`, `#1472`, `#1490`, `#1520`, `#1527`, `#1547`) |
| golden/\<rule-id\>/ | Frozen `golden.json` metadata plus `shown/` and `held/` sample files (real PR splits and TypeScript-verified synthetic violating and near-miss variants) for each of the eight `rerail-test-*` rules |
| attacks/\<rule-id\>/ | Red-team misfire and evade fixture files generated while evaluating each rule |
