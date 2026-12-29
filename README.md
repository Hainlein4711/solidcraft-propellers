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

## Build & Test

```bash
./build.sh
```

## Feedback

Found a bug or need a specific hub or blade profile? [Open an issue](https://github.com/Hainlein4711/solidcraft-propellers/issues) or leave a comment on the Workshop page. Every comment is read and answered.

## Support

If this plugin saves you time, you can support its maintenance via [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
