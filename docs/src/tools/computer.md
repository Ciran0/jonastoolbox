# Anatomy of a computer

Students explore drawings of a computer, practise on them, build a PC, then carry out missions
on a simulated Windows desktop. The drawings, texts and code are original to this project;
Windows is a trademark of Microsoft, which has no part in it.

**Tool id:** `computer` · **Crates:** `jt-computer-engine`, `jt-computer`

## The chapters

Six chapters, 32 exercises.

| Chapter | The scene | Exercises |
|---|---|---|
| **Peripherals** | A desk with 15 elements: system unit, router, external drive, projector, screen, webcam, keyboard, mouse, speaker, headset, microphone, touchscreen, printer, scanner, USB stick | Find, name, what is it for; input, output or storage |
| **Ports** | The back of a PC, 14 ports | Find, name, what is it for; plug in the cables |
| **Inside the case** | An open PC, 14 components | Find, name, what is it for; **build the PC**; memory, storage and units |
| **The Windows desktop** | 14 elements: taskbar, Start, icons, shortcut, context menu, clock… | Find, name, what is it for |
| **Windows and files** | An explorer window, 15 elements: address bar, buttons, folder, file, extension… | Find, name, what is it for; file types; keyboard shortcuts |
| **Windows missions** | A desktop that works | 11 missions: Start menu, windows, new folder, rename, move, copy to a USB stick, recycle bin, follow a path, write and save, tidy up, shut down |

## Student view

- **Explore**: click an element of the drawing or of the list to read what it is, what it is
  for and a practical tip. Also made for the class projector.
- **Questions**: ten at a time, different at each attempt. A wrong answer shows the right one
  and why, and the question returns at the end.
- **Build the PC**: choose a component and click its place, or drag it. The order matters (the
  cooler goes on the processor); the fans spin when everything is in.
- **Missions**: icons, double click, right click, drag and drop, windows, File Explorer,
  Notepad, recycle bin, Ctrl+C / X / V / S, Delete, F2. Each step is ticked when it is done,
  however the student did it. "How do I do it?" explains the current step.
- **Stars**: one for finishing, two from 80 % right the first time, three for no mistakes. A
  completed mission has three: trying things out is not a mistake.

Everything can be done by clicking. Scenes, questions and the assembly also work with the
keyboard (Tab and Enter). The missions are meant for a mouse; they fit on a phone, where the
buttons of the windows replace the right click and dragging.

Exploring is not recorded: the count of discovered elements restarts with the page. A mission
or an exercise left before its end is not saved.

## Teacher view

- **Class settings**: which chapters are open; free order (default) or one exercise after the
  other; help in the missions.
- **Results**, students × chapters: stars, exercises finished, time, last activity.
- **A student**: best stars and attempts for each exercise, and what they miss most.
- **The most difficult notions** of the class: what the most students missed comes first.

Teachers trying the student view have every chapter open.

## Engine (`jt-computer-engine`)

| Module | Role |
|---|---|
| `parts` | The five scenes: name, role and tip of each element |
| `bank` | Other questions: groups, file types, cables, units, shortcuts |
| `quiz` | Questions drawn from a seed, and a session in which missed questions return |
| `assembly` | The components, their places and what must come first |
| `desktop` | The simulated computer: files, windows, clipboard, recycle bin, and every action |
| `missions` | The missions: a computer at the start and steps, each a condition on its state |
| `activities` | The list of exercises and the grading |

The names and texts are in the engine; the drawings are SVG in `tools/computer/ui/src/art.rs`,
one per element, coloured by classes of `style/main.css`.

**Adding an element** takes an entry in `parts` and a drawing with the same id in `art`; a test
fails if either is missing. **Adding a mission** takes an entry in `missions` and one in
`activities`. Ids of elements and exercises are stored with the results: never rename them.

Unit tests check that the questions of every exercise have valid answers, that every mission
can be completed and replays identically, that the PC can be built, and the rules of the
simulated desktop (a folder cannot move into itself, an unsaved text is not lost…).

## Server functions and trust

| Function | Who | What it does |
|---|---|---|
| `my_overview` | tool access | Settings and results of the signed-in user |
| `submit_exercise` | tool access | Refuses closed exercises; replays the answers and records the result |
| `class_overview`, `save_computer_settings` | teacher who owns the class | The teacher view |

The browser sends what the student did, never a score: the answers with the seed of the
questions, the moves of the assembly, or the actions of the mission. The server replays them
(at most 300 answers, 200 moves or 400 actions, on a computer with at most 80 files) and
refuses work that is not finished. The seed comes from the browser, so a determined student
could choose easier questions; this is practice, not an exam. The time spent is also measured
by the browser, and limited to an hour.

## Recorded activity

`exercise_done` V1 `{ activity, correct, total, stars, missed, duration_ms }`, one per finished
exercise. `missed` lists ids of elements or questions. Texts typed in Notepad and the names
given to files are replayed, then forgotten: they are never stored.

## Ideas for later

- Laptop and smartphone scenes, Windows settings (sound, network, printers).
- Questions written by the teacher.
- More missions: search, compressed folders, screenshots.
