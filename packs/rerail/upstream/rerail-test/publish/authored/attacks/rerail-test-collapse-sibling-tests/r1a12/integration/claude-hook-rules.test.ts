// integration/claude-hook-rules.test.ts lines 607-631 (inside describe "in a checkout replaced at its path while the session runs")
    it("checks the next edit with no rule of the removed clone's when the clone there has none", async () => {
      const { app, replace } = await twoClones("replaced-by-none", { packs: ["complexity"] }, {});
      const session: Session = { id: "replaced-by-none-session", projectDir: app };
      await startSession(session);
      const before = join(app, "src", "a", "before_replace.py");
      expectSteeredByStop(session, [await writeTooComplex(session, before), await endTurn(session)], [before]);

      await replace();
      await nextPrompt(session, "prompt-2");
      expectNoSteer([await writeTooComplex(session, join(app, "src", "b", "after_replace.py")), await endTurn(session, "prompt-2")]);
    }, 120_000);

    it("checks the next edit with the rules of the clone there, which the removed clone did not have", async () => {
      const { app, replace } = await twoClones("replaced-by-rules", {}, { packs: ["complexity"] });
      const session: Session = { id: "replaced-by-rules-session", projectDir: app };
      await startSession(session);
      expectNoSteer([await writeTooComplex(session, join(app, "src", "a", "before_replace.py")), await endTurn(session)]);

      await replace();
      await nextPrompt(session, "prompt-2");
      const after = join(app, "src", "b", "after_replace.py");
      expectSteeredByStop(session, [await writeTooComplex(session, after), await endTurn(session, "prompt-2")], [after]);
    }, 120_000);
