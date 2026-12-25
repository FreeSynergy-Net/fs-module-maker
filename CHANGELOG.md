# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the empty sheet module fs-module-maker with its CI callers; the sheet follows.
- Fold (workflow workflow-maintenance; AI-assisted by Claude Sonnet 5.5): the natives of the module are here: the code of `fs-lib-maker` 0.0.1 (never released; its repo goes to the user's delete list) and `fs-lib-maker-symbios` (never released; its repo goes to the user's delete list) moved in as a pure move without history. New public API of this crate: `MakeModel`, `FigureGenerator`, `Rigger` (`HumanoidRigger`), `Makers`, `NullMaker`, `Recipe`, `Parameter`, `Unit`, `Being` (`BOX`, `HUMANOID`, `QUADRUPED`, `WINGED`, `fixed`), `GeneratorText`, `MakeError` (with `NoText`, code `maker-no-text`), the conformance kit behind the feature `conformance` (seven rules, `fs_module_maker::kit`), and behind the feature `symbios` the module `symbios` (`SymbiosMaker`, `CodeError`, `MAX_CODE_CHARS`; symbios-avatar pinned `=0.26.2`, no type of it in a public signature). The sheet of the module follows. The repo is a hybrid module: the sheet (`commands.toml`, `metainfo.xml`, `texts/`) lives in `sheet/`, the natives crate at the root; one tag for the repo, the tag is the release of `sheet/metainfo.xml` (the tool's `fs-blueprint commands --hybrid` answers 0.1.0). Symbios share code: a text over four bytes per allowed character is refused before any character is counted, and the foreign decoder's error in `CodeError::Malformed` is cut to its first line of at most 200 characters.
