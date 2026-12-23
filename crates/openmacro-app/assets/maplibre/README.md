# MapLibre GL JS 6.20.0

The [map component](../../src/components/near_map.rs) loads these files from the local app bundle. [Near me](../../../../docs/EAT_OUT_NEAR_ME.md#current-experience) uses local venue search. Opening the map makes separate network requests to OpenFreeMap for the visible area. See [data flows](../../../../SECURITY.md#where-data-goes).

The files below are copied unchanged from the `maplibre-gl` 6.20.0 npm package’s `dist/` folder.

- `maplibre-gl.mjs`: the library, loaded with `import()`.
- `maplibre-gl-worker.mjs`: its worker, given to `setWorkerUrl`.
- `maplibre-gl.css`: its styles.

The [upstream package](https://registry.npmjs.org/maplibre-gl/-/maplibre-gl-6.20.0.tgz) has integrity `sha512-7manvqXeNoN0mKRzenYDopkb3VW9j7iag45RvopkOVFZ7c+La7CBWtK8eBS5bKrI6NyxqAIxPxIG1PMcotcY1w==`.

The library uses the [BSD-3-Clause licence](LICENSE.txt).

To update, verify the new package, replace the three files and `LICENSE.txt` together, then update the version and integrity here. Check that the offline list still works, the online map loads its worker and the attribution stays visible.
