use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{self, NO_BODY, OVERRUN, PlanError, Step};
use crate::propeller::airfoil_station;

const ROTOR_NAME: &str = "EDF Rotor";
const SHROUD_NAME: &str = "EDF Shroud";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub blades: u32,
    pub rotor_diameter: f64,
    pub hub_diameter: f64,
    pub height: f64,
    pub bore_diameter: f64,
    pub pitch_deg: f64,
    pub include_shroud: bool,
    pub tip_clearance: f64,
    pub shroud_wall: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let rotor_diameter = common::number(params, "rotor_diameter", 70.0, (40.0, 180.0))?;
    let hub_diameter = common::number(params, "hub_diameter", 24.0, (12.0, 60.0))?;
    if hub_diameter >= rotor_diameter * 0.7 {
        return Err(common::field(
            "hub_diameter",
            "must be smaller than 70% of rotor_diameter",
        ));
    }
    let bore_diameter = common::number(params, "bore_diameter", 5.0, (2.0, 16.0))?;
    if bore_diameter >= hub_diameter - 3.0 {
        return Err(common::field(
            "bore_diameter",
            "must leave at least 1.5 mm hub wall",
        ));
    }
    Ok(Request {
        blades: common::integer(params, "blades", 7, (5, 11))?,
        rotor_diameter,
        hub_diameter,
        height: common::number(params, "height", 20.0, (12.0, 45.0))?,
        bore_diameter,
        pitch_deg: common::number(params, "pitch_deg", 35.0, (20.0, 55.0))?,
        include_shroud: common::boolean(params, "include_shroud", true)?,
        tip_clearance: common::number(params, "tip_clearance", 0.8, (0.4, 2.5))?,
        shroud_wall: common::number(params, "shroud_wall", 3.0, (2.0, 6.0))?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let radius = r.rotor_diameter * 0.5;
    let hub_r = r.hub_diameter * 0.5;
    let cx = x0 + radius;
    let cy = radius;
    let cz = r.height * 0.5;

    let mut out = vec![common::cylinder_step(
        0,
        true,
        ROTOR_NAME,
        [cx, cy, 0.0],
        r.hub_diameter,
        r.height,
        None,
        "new",
    )];

    let r_root = (hub_r * 0.75).max(r.bore_diameter * 0.5 + 1.5);
    let r_mid = (r_root + radius) * 0.5;
    let pitch_lead = 2.0 * PI * r_mid * (r.pitch_deg * PI / 180.0).tan();
    let chord = (r.height * 0.75).min(24.0);

    let stations = [
        (r_root, chord * 0.9, 2.2),
        (r_mid, chord, 1.9),
        (radius, chord * 0.85, 1.6),
    ];

    let mut sections = Vec::new();
    for (idx, &(rad, ch, th)) in stations.iter().enumerate() {
        let twist = (pitch_lead / (2.0 * PI * rad)).atan().clamp(0.25, 1.15);
        let poly = airfoil_station(cy, cz, ch, th, twist);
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
            "targets": [ROTOR_NAME],
            "name": "EdfBlade",
        }),
        part: NO_BODY,
        creates: false,
    });

    out.push(Step {
        command: "solid.pattern.circular",
        params: json!({
            "features": ["EdfBlade"],
            "axis": {"origin": [common::round(cx), common::round(cy), 0.0], "dir": [0.0, 0.0, 1.0]},
            "count": r.blades,
            "angle": 360.0,
        }),
        part: NO_BODY,
        creates: false,
    });

    out.push(common::cylinder_step(
        0,
        false,
        ROTOR_NAME,
        [cx, cy, -OVERRUN],
        r.bore_diameter,
        r.height + 2.0 * OVERRUN,
        None,
        "cut",
    ));

    if r.include_shroud {
        let inner_r = r.rotor_diameter * 0.5 + r.tip_clearance;
        let outer_r = inner_r + r.shroud_wall;
        let shroud_h = r.height * 1.4;
        let flare_h = (shroud_h * 0.25).min(6.0);
        let flare_r = inner_r + r.shroud_wall * 0.65;
        let scx = x0 + r.rotor_diameter + 12.0 + outer_r;
        let scy = cy;

        let wall_pts = vec![
            [scx + inner_r, 0.0],
            [scx + outer_r, 0.0],
            [scx + outer_r, shroud_h],
            [scx + flare_r, shroud_h],
            [scx + inner_r, shroud_h - flare_h],
        ];
        out.push(common::sketch_step(
            common::SKETCH_CREATE,
            json!({"plane": "XZ", "offset": common::round(scy)}),
        ));
        out.push(common::polygon(&wall_pts));
        out.push(common::sketch_step("sketch.finish", json!({})));
        out.push(Step {
            command: "solid.revolve",
            params: json!({
                "sketch": common::sketch_ref(3),
                "axis": {"origin": [common::round(scx), common::round(scy), 0.0], "dir": [0.0, 0.0, 1.0]},
                "angle": 360.0,
                "operation": "new",
                "body_name": SHROUD_NAME,
            }),
            part: 1,
            creates: true,
        });
    }

    out
}

pub fn reply(r: &Request, names: &[String]) -> Value {
    json!({
        "bodies": names,
        "blades": r.blades,
        "rotor_diameter_mm": r.rotor_diameter,
        "include_shroud": r.include_shroud,
        "print_orientation": "Print rotor and shroud flat on Z = 0.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edf_creates_two_bodies_with_shroud() {
        let r = request(&json!({})).unwrap();
        let s = steps(&r, 0.0);
        assert_eq!(s.iter().filter(|st| st.creates).count(), 2);
    }
}
