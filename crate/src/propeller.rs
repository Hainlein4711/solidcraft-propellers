use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{self, Block, NO_BODY, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Propeller";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub blades: u32,
    pub diameter: f64,
    pub hub_diameter: f64,
    pub hub_height: f64,
    pub bore_diameter: f64,
    pub pitch_deg: f64,
    pub blade_chord: f64,
    pub blade_thickness: f64,
    pub d_flat: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let diameter = common::number(params, "diameter", 120.0, (40.0, 300.0))?;
    let hub_diameter = common::number(params, "hub_diameter", 24.0, (10.0, 60.0))?;
    if hub_diameter >= diameter * 0.65 {
        return Err(common::field(
            "hub_diameter",
            "must be smaller than 65% of diameter",
        ));
    }
    let bore_diameter = common::number(params, "bore_diameter", 5.0, (2.0, 20.0))?;
    if bore_diameter >= hub_diameter - 3.0 {
        return Err(common::field(
            "bore_diameter",
            "must leave at least 1.5 mm hub wall around the bore",
        ));
    }
    Ok(Request {
        blades: common::integer(params, "blades", 3, (2, 7))?,
        diameter,
        hub_diameter,
        hub_height: common::number(params, "hub_height", 18.0, (8.0, 50.0))?,
        bore_diameter,
        pitch_deg: common::number(params, "pitch_deg", 26.0, (10.0, 55.0))?,
        blade_chord: common::number(params, "blade_chord", 22.0, (8.0, 60.0))?,
        blade_thickness: common::number(params, "blade_thickness", 2.4, (1.2, 8.0))?,
        d_flat: common::boolean(params, "d_flat", false)?,
    })
}

/// Closed cambered airfoil polygon in local (chord, thickness) coordinates,
/// rotated by `twist_rad` around `(0, 0)` and shifted to `(cy, cz)`.
pub fn airfoil_station(
    cy: f64,
    cz: f64,
    chord: f64,
    thickness: f64,
    twist_rad: f64,
) -> Vec<[f64; 2]> {
    let pts_local: [(f64, f64); 8] = [
        (-0.50, 0.00),
        (-0.35, 0.48),
        (-0.05, 0.62),
        (0.30, 0.42),
        (0.50, 0.05),
        (0.30, -0.22),
        (-0.05, -0.32),
        (-0.35, -0.28),
    ];
    let (s, c) = twist_rad.sin_cos();
    pts_local
        .iter()
        .map(|&(u, v)| {
            let lx = u * chord;
            let ly = v * thickness;
            let rx = lx * c - ly * s;
            let ry = lx * s + ly * c;
            [common::round(cy + rx), common::round(cz + ry)]
        })
        .collect()
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let radius = r.diameter * 0.5;
    let hub_r = r.hub_diameter * 0.5;
    let cx = x0 + radius;
    let cy = radius;
    let cz = r.hub_height * 0.5;

    let mut out = vec![common::cylinder_step(
        0,
        true,
        BODY_NAME,
        [cx, cy, 0.0],
        r.hub_diameter,
        r.hub_height,
        None,
        "new",
    )];

    // 3-station twisted blade loft along +X from inside hub to blade tip
    let r_root = (hub_r * 0.72).max(r.bore_diameter * 0.5 + 1.5);
    let r_mid = r_root + (radius - r_root) * 0.52;
    let r_tip = radius;

    let ref_r = r_mid.max(12.0);
    let pitch_lead = 2.0 * PI * ref_r * (r.pitch_deg * PI / 180.0).tan();
    let max_chord = r.hub_height * 1.35;

    let stations = [
        (r_root, (r.blade_chord * 0.72).min(max_chord), r.blade_thickness * 1.25),
        (r_mid, r.blade_chord.min(max_chord * 1.25), r.blade_thickness),
        (r_tip, (r.blade_chord * 0.58).min(max_chord), (r.blade_thickness * 0.72).max(1.2)),
    ];

    let mut sections = Vec::new();
    for (idx, &(rad, chord, thick)) in stations.iter().enumerate() {
        let twist = (pitch_lead / (2.0 * PI * rad)).atan().clamp(0.12, 1.15);
        let poly = airfoil_station(cy, cz, chord, thick, twist);
        out.push(common::sketch_step(
            common::SKETCH_CREATE,
            json!({"plane": "YZ", "offset": common::round(cx + rad)}),
        ));
        out.push(common::polygon(&poly));
        out.push(common::sketch_step("sketch.finish", json!({})));
        sections.push(json!({"sketch": common::sketch_ref(idx)}));
    }

    out.push(Step {
        command: "solid.loft",
        params: json!({
            "sections": sections,
            "operation": "join",
            "targets": [BODY_NAME],
            "name": "PropBlade",
        }),
        part: NO_BODY,
        creates: false,
    });

    if r.blades > 1 {
        out.push(Step {
            command: "solid.pattern.circular",
            params: json!({
                "features": ["PropBlade"],
                "axis": {"origin": [common::round(cx), common::round(cy), 0.0], "dir": [0.0, 0.0, 1.0]},
                "count": r.blades,
                "angle": 360.0,
            }),
            part: NO_BODY,
            creates: false,
        });
    }

    // Central shaft bore (cut after patterning so bore stays clean)
    out.push(common::cylinder_step(
        0,
        false,
        BODY_NAME,
        [cx, cy, -OVERRUN],
        r.bore_diameter,
        r.hub_height + 2.0 * OVERRUN,
        None,
        "cut",
    ));

    if r.d_flat {
        let flat_x = cx + r.bore_diameter * 0.36;
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::new(
                [flat_x, cy - r.bore_diameter * 0.6, -OVERRUN],
                [cx + r.bore_diameter * 0.55, cy + r.bore_diameter * 0.6, r.hub_height + OVERRUN],
            ),
            "join",
        ));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "blades": r.blades,
        "diameter_mm": r.diameter,
        "pitch_deg": r.pitch_deg,
        "bore_diameter_mm": r.bore_diameter,
        "print_orientation": "Print flat on the hub bottom (Z = 0) with tree supports under the blade trailing edges.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn propeller_defaults_and_validation() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.blades, 3);
        assert!(request(&json!({"blades": 9})).is_err());
        assert!(request(&json!({"hub_diameter": 95.0, "diameter": 120.0})).is_err());
    }

    #[test]
    fn propeller_generates_loft_and_pattern() {
        let r = request(&json!({"blades": 5})).unwrap();
        let s = steps(&r, 0.0);
        assert!(s.iter().any(|st| st.command == "solid.loft"));
        assert!(s.iter().any(|st| st.command == "solid.pattern.circular"));
    }
}
