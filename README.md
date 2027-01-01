# wega-layout

Layout, text, images and display lists for the Wega browser. One of the module repositories joined by [wega](https://github.com/wulfnb/wega).

| Crate | Path | Purpose |
|---|---|---|
| `wega-display-list` | `graphics/display-list` | Display items, stacking contexts and paint order |
| `wega-image` | `graphics/image` | Bounded raster and SVG decoding of authorized bytes |
| `wega-layout-block` | `layout/block` | Block formatting context, floats and positioned children |
| `wega-layout-core` | `layout/core` | Layout box tree, box model, layout context and the formatting-context dispatch hook |
| `wega-layout` | `layout/engine` | Layout entry point: wires the formatting contexts together and re-exports them |
| `wega-layout-flex` | `layout/flex` | Flexbox layout |
| `wega-layout-grid` | `layout/grid` | CSS Grid layout |
| `wega-layout-inline` | `layout/inline` | Inline formatting context and intrinsic sizing |
| `wega-layout-table` | `layout/table` | Table layout |
| `wega-layout-text` | `layout/text` | Text shaping, measurement and line breaking (Parley) |

Depends on: [wega-css](https://github.com/wulfnb/wega-css), [wega-dom](https://github.com/wulfnb/wega-dom).

## Develop

    cargo test --workspace --all-features -- --test-threads=1
    cargo clippy --workspace --all-targets --all-features -- -D warnings

To build the browser against a local checkout of this repository, use
`scripts/local-modules.py` in `wega`.

## Release

1. Merge to `main` and wait for CI. Tag only a commit whose "Wega with this change" job passed:
   it builds the browser with this repository's commit and runs the engine suite on Linux.
2. Tag the commit: `git tag vX.Y.Z && git push origin vX.Y.Z`. Never move a published tag.
3. Update the repositories that depend on it, in order, then `wega` with `scripts/bump-module.py`.

Every repository in one build must use the same tag of this one; two tags give two
incompatible copies of each type.
