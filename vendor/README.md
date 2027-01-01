# Vendored sources

Split from `wega/engines/vendor`. Paths starting with `engines/` refer to that repository before the split.

## Skia adapter (`blitz/`)

`anyrender_skia` 0.12.0 is pinned by archive SHA-256 in `sources.json`.
`blitz/patches/anyrender_skia.patch` multiplies color and glyph-brush alpha instead of overwriting
the color's alpha (transparent text was otherwise black). Run `python3 scripts/verify-engine-vendor.py`
to compare every file with the published archive plus its patches.

## MSVC Skia and V8 coexistence (26 October 2026)

`skia-bindings` 0.153.3 is also pinned in `sources.json`, with the exact
`blitz/patches/skia-bindings.patch` delta. Its upstream Windows binary is built
with `_HAS_EXCEPTIONS=0`. MSVC STL then defines an inline `std::terminate` in
`SkExecutor`; V8 150.4.0's bundled libc++ supplies a non-COMDAT definition of the
same symbol. Linking both fails with LNK2005/LNK1169, independent of library
ordering. Merely selecting a different CRT does not remove that definition.

On MSVC targets, the patch bypasses incompatible upstream binary downloads and
builds Skia with `/U_HAS_EXCEPTIONS /D_HAS_EXCEPTIONS=1 /EHsc`. MSVC STL then uses
the CRT's `::terminate` declaration. Bindgen and the C++ shim use the same header
and unwind configuration. The upstream choice of `/MD` or `/MT` continues to
follow Cargo's `crt-static` feature. Other targets retain upstream binary-cache
behavior. This patch applies to direct Cargo builds, tests, the helper installer
and CD without relying on runner environment flags. Windows needs the normal
Skia source-build prerequisites (LLVM, Python, Ninja and Visual Studio C++).
The first Windows build takes longer; its compiled output remains cacheable.
No duplicate-symbol errors are suppressed.

The original bindings MIT license and its pinned source/hash are included in
`blitz/licenses/`, alongside Skia's BSD notice. Run the same vendor verifier to
check all eleven source archives and their documented patches.

