use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{self, NO_BODY, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Blower Wheel";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub blades: u32,
    pub outer_diameter: f64,
    pub inner_diameter: f64,
    pub height: f64,
    pub bore_diameter: f64,
    pub blade_angle: f64,
    pub top_ring: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let outer_diameter = common::number(params, "outer_diameter", 75.0, (35.0, 160.0))?;
    let inner_diameter = common::number(params, "inner_diameter", 44.0, (18.0, 120.0))?;
    if inner_diameter >= outer_diameter - 8.0 {
        return Err(common::field(
            "inner_diameter",
            "must be at least 8 mm smaller than outer_diameter",
        ));
    }
    let bore_diameter = common::number(params, "bore_diameter", 5.0, (2.0, 16.0))?;
    if bore_diameter >= inner_diameter - 6.0 {
        return Err(common::field(
            "bore_diameter",
            "must fit inside the central hub",
        ));
    }
    Ok(Request {
        blades: common::integer(params, "blades", 12, (6, 24))?,
        outer_diameter,
        inner_diameter,
        height: common::number(params, "height", 20.0, (10.0, 45.0))?,
        bore_diameter,
        blade_angle: common::number(params, "blade_angle", 20.0, (0.0, 45.0))?,
        top_ring: common::boolean(params, "top_ring", true)?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let r_out = r.outer_diameter * 0.5;
    let r_in = r.inner_diameter * 0.5;
    let plate_t = 2.2;
    let cx = x0 + r_out;
    let cy = r_out;

    // Backplate disk
    let mut out = vec![common::cylinder_step(
        0,
        true,
        BODY_NAME,
        [cx, cy, 0.0],
        r.outer_diameter,
        plate_t,
        None,
        "new",
    )];

    // Central shaft hub
    let hub_d = (r.bore_diameter + 8.0).min(r.inner_diameter * 0.65);
    out.push(common::cylinder_step(
        0,
        false,
        BODY_NAME,
        [cx, cy, plate_t - 0.2],
        hub_d,
        r.height * 0.65,
        None,
        "join",
    ));

    // Single angled vane extruded from Z = plate_t - 0.2 up to r.height
    let blade_t = 1.6;
    let half_t = blade_t * 0.5;
    let ang = r.blade_angle * PI / 180.0;
    let r0 = r_in + 0.5;
    let r1 = r_out - 0.4;
    let dy_sweep = (r1 - r0) * ang.tan();

    let vane = vec![
        [cx + r0, cy - half_t],
        [cx + r1, cy + dy_sweep - half_t],
        [cx + r1, cy + dy_sweep + half_t],
        [cx + r0, cy + half_t],
    ];
    let vane_h = r.height - plate_t + 0.2;
    out.push(common::sketch_step(
        common::SKETCH_CREATE,
        json!({"plane": "XY", "offset": common::round(plate_t - 0.2)}),
    ));
    out.push(common::polygon(&vane));
    out.push(common::sketch_step("sketch.finish", json!({})));
    out.push(Step {
        command: "solid.extrude",
        params: json!({
            "sketch": common::sketch_ref(0),
            "distance": common::round(vane_h),
            "operation": "join",
            "targets": [BODY_NAME],
            "name": "BlowerVane",
        }),
        part: NO_BODY,
        creates: false,
    });

    out.push(Step {
        command: "solid.pattern.circular",
        params: json!({
            "features": ["BlowerVane"],
            "axis": {"origin": [common::round(cx), common::round(cy), 0.0], "dir": [0.0, 0.0, 1.0]},
            "count": r.blades,
            "angle": 360.0,
        }),
        part: NO_BODY,
        creates: false,
    });

    if r.top_ring {
        let ring_t = 2.0;
        let ring_z = r.height - ring_t;
        out.push(common::cylinder_step(
            0,
            false,
            BODY_NAME,
            [cx, cy, ring_z],
            r.outer_diameter,
            ring_t,
            None,
            "join",
        ));
        out.push(common::cylinder_step(
            0,
            false,
            BODY_NAME,
            [cx, cy, ring_z - OVERRUN],
            r.inner_diameter,
            ring_t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    // Shaft bore
    out.push(common::cylinder_step(
        0,
        false,
        BODY_NAME,
        [cx, cy, -OVERRUN],
        r.bore_diameter,
        r.height + 2.0 * OVERRUN,
        None,
        "cut",
    ));

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "blades": r.blades,
        "outer_diameter_mm": r.outer_diameter,
        "inner_diameter_mm": r.inner_diameter,
        "top_ring": r.top_ring,
        "print_orientation": "Print flat on the backplate (Z = 0).",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blower_bounds() {
        assert!(request(&json!({})).is_ok());
        assert!(request(&json!({"inner_diameter": 72.0, "outer_diameter": 75.0})).is_err());
    }
}
