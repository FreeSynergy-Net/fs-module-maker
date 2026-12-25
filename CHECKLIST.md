# Checklist: fs-module-maker

DRAFT 3 of the plan (`.scratch/ideas/CUT-3d-games-and-makers.md`, sections 1a, 2, 5, 7, 8, 9; names are born final and wait for A1+A2's re-check and c7's family-word check). Owner C15. This repo is the SHEET module of makers: the kind `Maker` (a workflow kind `make`), the `Recipe` (generator key + typed axes, whole numbers, stored as rows, never JSON) and the OBJECT makers (book, bread, furniture, tools). The base trait, the registry and the generator wrappers are LIBS in their own repos (below). Local first.

PRIORITY (user, 23.12.): CHARACTERS and maker tools first; games later; book and bread are only examples.

- [ ] The kind `Maker` = a kind of WORKFLOW (`make`): input a `Recipe`, output ONE `Model` at TRUE size (glTF metres); a registry keyed by generator and by CPC 2.1 class (in the natives of this crate) picks the maker; the null maker draws a labelled box of the given size (never an error, never a silent change)
- [x] (22.12.2026, `sheet/commands.toml` + `sheet/texts/en.mf2`, branch c15/recipe-sheet: kinds Recipe and Axis; open: the host check of the sheet, `contract_version` and German texts) The `Recipe` sheet: a generator key + typed axis rows (range, unit, default as data, floors as data), reroll from a seed
- [ ] Every made Model passes the same model gate as an imported one (the sealed runner's split-mode gate; runner landed at 309b31f4, no tag); makers trust no generator
- [ ] Object makers (no maintained generator crate exists: our own small makers over simple meshes box/lathe/extrusion, or a figure as a parts list) behind the same trait: book from pages (cover from an fs-writers document, card at C12), bread from a recipe (card at C2), later furniture and tools; examples only, after the characters
- [ ] Waits for: the `Model` sheet (fs-module-model); the user's open questions are NOT decided here

## Other repos this plan needs from the strategy
Further generators are features and modules of THIS crate (no `fs-lib-*` any more): `human` (MakeHuman CC0 humans through `human_editor`; verify its licence mismatch and the CMU mocap file that must NOT be shipped; MakeHuman assets CC0, its code AGPL and never used), later `verdant` (plants). Repos: `fs-module-3d-figure` (the stored Figure, the user's name), program `fs-figures` (zero code: figure list + editor, scene beside sliders).
- [x] (22.12.2026, `texts/de.mf2`, local branch c15/maker-de) German texts (`texts/de.mf2`, Haiku translation)
- [ ] The sheet check by the host (`fs-blueprint commands`), and that a kind of ANOTHER module may extend `Recipe` (Figure in fs-module-3d-figure): card to the host owner if not

## Natives (moved in from fs-lib-maker and fs-lib-maker-symbios, 25.12.2026; done lines dropped)
- [ ] Release 0.1.0 through the CI after an advisor row; then tell the consumers (fs-module-3d-figure and the runner take it by registry version, never by path)
- [ ] `Rigger` for imported VRM 1.0 / glTF models (same object, bone map by humanoid bone name)
- [ ] A made model passes the same model gate as an imported one (host side: the model gate of the host and fs-module-model; the owner of the host decides)
- [ ] Symbios: more axes (face, eyes, hair, outfit, coat of animals) as parameters, still whole numbers
- [ ] Symbios: rigging of quadruped and winged beings (`Rigger` objects) so the shared moves can play on them
- [ ] Symbios: a model writer: symbios has no GLB writer yet ("still ahead" upstream): our own small writer with a conformance row, or a PR upstream from the user's profile (CLAUDE.md 10)
- [ ] Symbios: verify licence, Bevy version and activity of symbios-avatar again at each pin (young crate, one maintainer, MIT)
- [ ] Symbios: build behind a feature: `Avatar::build` (bevy-free core) hands the runner a neutral mesh and skeleton; output caps (vertices, bones, build time) in the runner; never `bevy_symbios_avatar` (its bevy pin would chain the engine)
- [ ] Symbios: the generator declares which standard moves it plays (`move.walk` by the one `scene.model.play`; procedural gait or clip is the adapter's business)
- [x] (25.12.2026) The repo is a hybrid module (a sheet plus natives): the sheet is in `sheet/`, the natives crate at the root. Evidence: `fs-blueprint commands --hybrid .` answers `{"hybrid":true,"sheet":"sheet","version":"0.1.0"}` and `--sheet .` is rc 1; the gates step `commands` is rc 0 (log gates-like-ci-maker-fold-6); the CI step `release-inputs` at the pushed sha is read at its run (it was red at 6d41bffe for the old layout).
- [ ] Rename the kit feature `conformance` to `kit` like fs-module-git (one word for the same thing in every module), at the first breaking change
- [ ] Record why `rust-version` is 1.99 while the family floor is 1.95 (a reason in the manifest comment, or lower it)
- [ ] Symbios share code: refuse by `code.len() > 4 * MAX_CODE_CHARS` (bytes) BEFORE `chars().count()`, so a huge text is never walked
- [ ] Symbios `CodeError::Malformed`: cut the foreign decoder's error text to ONE line of at most 200 characters
- [ ] Split `src/symbios/axes.rs` (226 lines, over the 200-line warn level of the rules script)

Prepared with the help of an AI assistant (Claude).
