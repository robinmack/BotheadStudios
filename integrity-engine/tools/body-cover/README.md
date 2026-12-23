# body-cover

Bakes what covers a body's surface into the pyramid of fraction tiles the engine streams
(`engine::terra::cover`, docs/73 §8.8, docs/46 row 110).

```
cargo run --release --manifest-path tools/body-cover/Cargo.toml -- \
  --cgls-lc100 <folder of the survey's .tif layers> --levels 4..6 --then-by 3 --out <folder> \
  --radius-m 6371000 --body earth --source "<what it is>" --attribution "<citation>" \
  --licence "CC BY 4.0"
```

`--then-by 3` adds one more level, three times coarser than the last (21 km a texel for this
survey): the level the engine holds for the whole body.

The output folder holds `<level>/<tile row>/<tile column>.png`, `manifest.json` and a
`README.md` naming the source. It is derived data: delete it and run this again.

One adapter exists, for the Copernicus Global Land Service 100 m cover-fraction layers and
forest-type layer (epoch 2019). Level 4 needs about 17 GB of memory and nine minutes.
