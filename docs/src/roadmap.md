# Roadmap and open questions

Each phase ends with a tagged release deployed to production. The typing tool comes first
because it is the simplest complete tool: it proves the tool contract, activity records and
teacher statistics end to end before the big engines are written.

| Phase | Deliverable | Done when |
|---|---|---|
| **0. Foundation** ✅ code | Workspace scaffold, CI green, Docker image, dev/staging/production deployment files, `/health` | A merge to `main` appears on staging without manual steps |
| **1. Accounts & classes** ✅ code | Login/logout, teacher account CLI, classes, bulk student creation, password reset, printable login cards, tool access per class, FR/EN switch, progress grid, an `example` tool proving the tool contract, `xtask new-tool` | The teacher can create a class of 25 students and print their cards in under 5 minutes |
| **2. Typing (Dactylo)** ✅ code | Lessons for Belgian AZERTY, speed test, stats, teacher grid and student trend | A class uses it for a full lesson |
| **3. Memory games** ✅ code | 3 games first (digit span, Corsi, n-back), adaptive staircase | Students play, teacher sees levels |
| **4. Circuit simulator** ✅ code | Editor, NAND → basic gates → adder levels, sandbox, saved designs | First 10 levels playable |
| **5. GDScript tutorial** ✅ code | Interpreter for the core subset, first 10 lessons with checks, visual grid exercises | A class completes the first chapter |
| **6. Anatomy of a computer** ✅ code | Five scenes to explore, exercises, PC assembly, missions on a simulated Windows desktop | A class completes the missions |
| **7. HTML and CSS** ✅ code | Lessons with examples to change, drawings to copy, playground | A class wins its first stars |
| Later | Self-running clock and CPU levels, GDScript classes/signals, more memory games, more tools | — |

**Status (2027-01-02):** all the code of phases 0 to 7 is written: the platform and six tools
([Dactylo](tools/typing.md): 30 lessons; [working memory](tools/memory.md): 8 games;
[GDScript](tools/gdscript.md): 16 lessons, 35 exercises; [circuits](tools/circuits.md):
24 levels and a sandbox; [anatomy of a computer](tools/computer.md): 32 exercises;
[HTML and CSS](tools/css.md): 16 lessons, 26 exercises and 18 battles). Staging and dev run
on the server; **production is not deployed yet** and no real student has used the app, so no
phase has met its "done when" in class.

## Next steps

1. **Go live safely**: the checklist in
   [Accounts, security and privacy](security-privacy.md#before-real-students-use-it), then the
   first release `v0.1.0`.
2. **Pilot with one class** and one tool (Dactylo is the simplest), then fix what the lesson
   shows before building more.
3. **Automated end-to-end tests** of the main journeys (`e2e/` is empty).
4. **End of school year**: delete or export a whole class at once; move a student to another
   class with their progress; correct a name.
5. Progress over time (charts) for the teacher; assigning a lesson to a class.
6. More content and tools, chosen from what the pilot shows.

## Decisions taken (2026-12-20)

| Question | Decision |
|---|---|
| Domain | `jonastoolbox.be` |
| Budget | ≈ €7-10/month accepted: Hetzner VPS (actual: ≈ €8 now, ≈ €12-14 with off-site backups, see [Hosting](hosting.md)) |
| Environments | local development, **dev** (`dev.jonastoolbox.be`), **staging** (`staging.jonastoolbox.be`), **production** (`jonastoolbox.be`) — see [Hosting](hosting.md#environments) |
| Repository | **Public** (`github.com/Ciran0/jonastoolbox`): unlimited CI minutes, docs on GitHub Pages |
| Languages | Code and docs in English; UI in French by default, switchable to English |
| School | Agreed, as a personal teacher tool used in Jonas' own classes |
| Keyboards | Belgian AZERTY |
| Priority | Build the backbone (phases 0 and 1) before any tool |

## Open questions

1. **Colleagues** — should other teachers get accounts one day? The model allows it; the UI for
   it is not planned yet. (default: not now)
2. **Licence** — a public repository without a licence is "all rights reserved": people can
   read the code but not reuse it. Open-source it (e.g. AGPL/MIT) so colleagues can reuse it?
   (default: all rights reserved)
