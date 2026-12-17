# Contributing to Glitcher

Thanks for considering a contribution. Glitcher is an editable glitch-art tool, and improvements should keep source media safe while making effect behavior clear and repeatable.

## Before making a change

- Search existing issues and discussions before opening a request.
- For large features, describe the user workflow and limits first. Video playback, keyframes, and codec-level datamoshing are separate projects from the current frame-scrub and export pipeline.
- Do not send private media in issue reports. Use a small synthetic or freely licensed sample when possible.

## Local checks

```sh
cargo fmt --check --manifest-path native/Cargo.toml
cargo check --locked --manifest-path native/Cargo.toml
cargo test --locked --manifest-path native/Cargo.toml
```

Pull requests should explain the user-visible change, supported formats, any external runtime requirement, and how the change was checked. Update the README or user/developer guide when behavior or packaging changes.

## Effect changes

- Add effects through the shared `Effect` / `EffectStep` model.
- Keep image operations bounded by the media-size checks and avoid mutating the input file.
- Preserve alpha where meaningful; document cases where codec encoding changes it.
- Keep seeded randomness reproducible and serialize effect parameters in `.gkc` compositions.
- Add or update focused tests for pixel behavior, masks, frame sequences, and serialization when practical.

## Licensing

Contributions must be compatible with the project's GPL-3.0-or-later license. For third-party images, fonts, or other assets, include their source and license information.
