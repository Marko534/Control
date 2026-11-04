# Control

## Build first

``` bash
flatpak-builder --force-clean _build me.markoilioski.Control.json
```

## Repetetive build

```bash
flatpak-builder --run _build me.markoilioski.Control.json ninja -C _build
```

## Run

```bash
flatpak-builder --run _build me.markoilioski.Control.json /app/bin/control
```
