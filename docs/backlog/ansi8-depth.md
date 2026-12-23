# An 8-colour depth

2026-12-12

gpur asked for an `Ansi8` depth for `TERM=linux`, with bold standing in for the
bright colours (for example a `needs_bold_for_bright` helper). The agreed 0.1.0
API has four depths, and `TERM=linux` resolves to `Ansi16`.

`ColorDepth` is [exhaustive](../design.md#declined), so adding the variant is a
breaking change.
