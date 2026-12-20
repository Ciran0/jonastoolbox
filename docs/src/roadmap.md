# Roadmap and open questions

Each phase ends with a tagged release deployed to production. The typing tool comes first
because it is the simplest complete tool: it proves the tool contract, activity records and
teacher statistics end to end before the big engines are written.

| Phase | Deliverable | Done when |
|---|---|---|
| **0. Foundation** | Workspace scaffold (all platform crates, empty), CI green, Docker image, staging and production deployed with a "hello" page and `/health` | A merge to `main` appears on staging without manual steps |
| **1. Accounts & classes** | Login/logout, teacher account CLI, classes, bulk student creation, password reset, login-card PDF, tool access per class, empty dashboard, `xtask new-tool` | The teacher can create a class of 25 students and print their cards in under 5 minutes |
| **2. Typing** | Lessons for Belgian AZERTY, stats, teacher grid and student trend | A class uses it for a full lesson |
| **3. Memory games** | 3 games first (digit span, Corsi, n-back), adaptive staircase | Students play, teacher sees levels |
| **4. Circuit simulator** | Editor, NAND → basic gates → adder levels, sandbox, saved designs | First 10 levels playable |
| **5. GDScript tutorial** | Interpreter for the core subset, first 10 lessons with checks, visual grid exercises | A class completes the first chapter |
| Later | Clocked circuits and CPU levels, GDScript classes/signals, more memory games, more tools | — |

## Open questions

These need a decision from Jonas; the documentation states the default that will be used if
nothing else is decided.

1. **Domain name** — which one? (default: buy `jonastoolbox.be` or similar)
2. **Hosting budget** — is ≈ €7-10/month for a Hetzner VPS acceptable, or does the school
   provide a server? (default: Hetzner)
3. **Repository visibility** — public (free unlimited CI, free docs on GitHub Pages, code
   visible to all) or private (2,000 CI minutes/month, docs only locally)? No student data is
   ever in the repository either way. (default: private)
4. **Languages** — UI in French with i18n ready for others; code and technical docs in English.
   Should the docs be in French instead? (default: as stated)
5. **School approval** — has the school's data protection officer been informed? Needed before
   real students sign in.
6. **Colleagues** — should other teachers get accounts one day? The model allows it; the UI for
   it is not planned yet. (default: not now)
7. **Student devices** — what computers and keyboard layouts do students use in class
   (Windows PCs, Chromebooks; Belgian AZERTY?) This drives the typing tool and browser support.
8. **Licence** — keep "all rights reserved", or open-source (e.g. AGPL/MIT) so colleagues can
   reuse it? (default: all rights reserved)
