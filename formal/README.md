# Formal models

Executable specifications of persistent-state transitions and their safety and progress properties.

- [Team upgrades and concurrent home-rule synchronization](upgrade/tla/README.md): bounded TLA+ models, TLC runners,
  counterexample controls and explicit implementation-refinement assumptions.
- [Lean upgrade-migration models](upgrade/lean/README.md): Lean 4 proofs, build instructions, assumptions and
  implementation correspondence.

Model checks and proofs apply to their definitions. They complement runtime tests; they do not prove the
TypeScript filesystem implementation without a refinement argument.
