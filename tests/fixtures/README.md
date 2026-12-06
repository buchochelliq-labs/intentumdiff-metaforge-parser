# Fixtures

`models/` is a copy of Metaforge's MFL models (`examples/**` and `packages/core/src/stdlib`) from
buchochelliq-labs/metaforge at `c8791e4`. The plugin and grammar corpus tests parse every `.mfl`
file under it and fail on any parse error, so new syntax needs a model here that uses it.
