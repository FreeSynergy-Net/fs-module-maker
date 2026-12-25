# fs-module-maker

Makers: workflows that make ONE 3D `Model` at true size from parameters (a book, a loaf of bread, a human), picked by the CPC class of the object. A null maker makes a labelled box.

The natives of this module (the crate `fs-module-maker`):

- `MakeModel`: the base trait. A maker turns a typed `Recipe` (a kind of being plus whole-number parameters, never a mesh) into a model: kinds, parameters with range and unit, check, reroll from a seed, text for the drawing half.
- `FigureGenerator`: a kind of `MakeModel` that makes beings; it carries a composed `Rigger` (the skeleton, a VRM humanoid bone list; imported models use the same object).
- `Makers`: the registry; `NullMaker`: a labelled box of the given size, the fallback.
- `kit` (feature `conformance`): the rules every maker keeps.
- `symbios` (feature `symbios`): the symbios-avatar generator behind the trait (humans, four-legged animals, winged beings); the foreign crate stays behind it.

Not in here: drawing (the engine adapter), a model writer (card). Working version, only lightly tested, may change. The sheet of the module (kinds `Maker`, `Recipe`) is still to come: see [CHECKLIST.md](CHECKLIST.md).

Part of [FreeSynergy](https://github.com/FreeSynergy-Net). Licensed under either of MIT or Apache-2.0, at your option. Prepared with the help of an AI assistant (Claude).
