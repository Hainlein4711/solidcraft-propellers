# Propellers & Impellers for SolidCraft

![Propellers & Impellers overview](images/workshop-card.png)

Parametric 3D-printable propellers, ducted EDF impellers, centrifugal blower wheels, and aerodynamic nose spinners in clean-room Rust/WebAssembly.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open Propellers & Impellers on [SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/propellers) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-propellers
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All four tools are in the **Propellers** drop-down.

| Tool | In the Propellers drop-down | Description |
|---|---|---|
| `propeller` | **Parametric Propeller** | 2–7 blade twisted airfoil propeller (`40–300 mm`), configurable mid-span pitch angle, chord, thickness, shaft bore, and optional D-flat key. |
| `ducted-impeller` | **Ducted EDF Impeller & Shroud** | 5–11 blade high-solidity rotor with optional bellmouth duct shroud and configurable tip clearance. |
| `blower-wheel` | **Centrifugal Blower Impeller** | 6–24 swept centrifugal vanes with backplate, central hub, shaft bore, and optional top stiffening ring. |
| `nose-spinner` | **Propeller Nose Spinner** | Revolved ogive, parabolic, or conical spinner with shaft bore and 0–4 blade root cutouts. |

## Previews

| 3-Blade Twisted Propeller | 5-Blade Marine Propeller | 7-Blade EDF Rotor & Shroud |
|---|---|---|
| ![3-blade propeller](images/propeller-3blade.png) | ![5-blade propeller](images/propeller-5blade.png) | ![7-blade EDF rotor and shroud](images/ducted-impeller.png) |

| 12-Vane Blower Wheel | Ogive Nose Spinner | 3-Blade Parabolic Spinner |
|---|---|---|
| ![12-vane centrifugal blower wheel](images/blower-wheel.png) | ![Ogive nose spinner](images/nose-spinner.png) | ![3-blade parabolic nose spinner](images/nose-spinner-3blade.png) |

## Works well with

- [Fan & Airflow](https://workshop.solidcraft.io/plugin/hainlein/fan-airflow) — fan guards, filter frames, ducts, and blower adapters
- [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry) — ogive/Von Kármán nose cones, centering rings, and fin cans
- [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit) — print orientation, preflight checks, and tolerance tests

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [Battery Holders](https://workshop.solidcraft.io/plugin/hainlein/battery-holders), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://workshop.solidcraft.io/plugin/hainlein/fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Latches & Joints](https://workshop.solidcraft.io/plugin/hainlein/latches-joints), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Found a bug or need a specific hub or blade profile? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/propellers) or [open an issue](https://github.com/Hainlein4711/solidcraft-propellers/issues). Every comment is read and answered.

## Build & Test

```bash
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Propellers & Impellers is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
