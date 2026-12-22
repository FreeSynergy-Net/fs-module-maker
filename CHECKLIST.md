# Checklist: fs-module-maker

DRAFT 3 of the plan (`.scratch/ideas/CUT-3d-games-and-makers.md`, sections 1a, 2, 5, 7, 8, 9; names are born final and wait for A1+A2's re-check and c7's family-word check). Owner C15. This repo is the SHEET module of makers: the kind `Maker` (a workflow kind `make`), the `Recipe` (generator key + typed axes, whole numbers, stored as rows, never JSON) and the OBJECT makers (book, bread, furniture, tools). The base trait, the registry and the generator wrappers are LIBS in their own repos (below). Local first.

PRIORITY (user, 23.12.): CHARACTERS and maker tools first; games later; book and bread are only examples.

- [ ] Repo set-up: the CI callers as a sheet module (`fs-release repo-init --kind module` still makes a Cargo crate = S-12 violation, and `--git`/module data mode are not on the tool main yet: c7, in progress): wait, do not make a crate around data
- [ ] The kind `Maker` = a kind of WORKFLOW (`make`): input a `Recipe`, output ONE `Model` at TRUE size (glTF metres); a registry keyed by generator and by CPC 2.1 class (in the lib `fs-lib-maker`) picks the maker; the null maker draws a labelled box of the given size (never an error, never a silent change)
- [x] (22.12.2026, `commands.toml` + `texts/en.mf2`, branch c15/recipe-sheet: kinds Recipe and Axis; open: the host check of the sheet, `contract_version` and German texts) The `Recipe` sheet: a generator key + typed axis rows (range, unit, default as data, floors as data), reroll from a seed
- [ ] Every made Model passes the same model gate as an imported one (the sealed runner's split-mode gate; runner landed at 309b31f4, no tag); makers trust no generator
- [ ] Object makers (no maintained generator crate exists: our own small makers over simple meshes box/lathe/extrusion, or a figure as a parts list) behind the same trait: book from pages (cover from an fs-writers document, card at C12), bread from a recipe (card at C2), later furniture and tools; examples only, after the characters
- [ ] Waits for: `fs-lib-maker` (M1), the `Model` sheet (fs-module-model); the user's open questions are NOT decided here

## Repos this plan needs from the strategy (born final, to be created when A1+A2 and c7 agree the names)
`fs-lib-maker` (base trait `MakeModel` + `FigureGenerator`, registry, conformance kit, null maker; C15), `fs-lib-maker-symbios` (pin + parameter table: humans, four-legged, winged animals; MIT; the GLB writer is missing upstream), `fs-lib-maker-human` (MakeHuman CC0 humans through `human_editor`; verify its licence mismatch and the CMU mocap file that must NOT be shipped; MakeHuman assets CC0, its code AGPL and never used), later `fs-lib-maker-verdant` (plants), `fs-module-3d-figure` (the stored Figure, the user's name), program `fs-figures` (zero code: figure list + editor, scene beside sliders).
- [x] (22.12.2026, `texts/de.mf2`, local branch c15/maker-de) German texts (`texts/de.mf2`, Haiku translation)
- [ ] The sheet check by the host (`fs-blueprint commands`), and that a kind of ANOTHER module may extend `Recipe` (Figure in fs-module-3d-figure): card to the host owner if not

Prepared with the help of an AI assistant (Claude).
