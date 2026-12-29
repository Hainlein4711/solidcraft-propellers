use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{self, Block, NO_BODY, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Nose Spinner";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub diameter: f64,
    pub length: f64,
    pub profile: String,
    pub wall: f64,
    pub bore_diameter: f64,
    pub blade_cutouts: u32,
    pub cutout_width: f64,
    pub cutout_height: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let diameter = common::number(params, "diameter", 36.0, (16.0, 80.0))?;
    let wall = common::number(params, "wall", 2.0, (1.4, 4.0))?;
    let bore_diameter = common::number(params, "bore_diameter", 5.0, (2.0, 14.0))?;
    if bore_diameter >= diameter - 2.0 * wall - 4.0 {
        return Err(common::field(
            "bore_diameter",
            "too large for spinner base diameter",
        ));
    }
    Ok(Request {
        diameter,
        length: common::number(params, "length", 42.0, (18.0, 90.0))?,
        profile: common::choice(
            params,
            "profile",
            "ogive",
            &["ogive", "parabolic", "conical"],
        )?,
        wall,
        bore_diameter,
        blade_cutouts: common::integer(params, "blade_cutouts", 2, (0, 4))?,
        cutout_width: common::number(params, "cutout_width", 12.0, (5.0, 28.0))?,
        cutout_height: common::number(params, "cutout_height", 10.0, (4.0, 24.0))?,
    })
}

fn radius_at(t: f64, r_base: f64, profile: &str) -> f64 {
    let u = (1.0 - t).clamp(0.0, 1.0);
    match profile {
        "conical" => r_base * u,
        "parabolic" => r_base * u.sqrt(),
        _ => r_base * (u * PI * 0.5).sin(), // ogive
    }
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let r_base = r.diameter * 0.5;
    let cx = x0 + r_base;
    let cy = r_base;
    let base_t = r.wall + 2.0;

    // Build outer revolved profile on XZ plane (sketch X = world X, sketch Y = world Z)
    let n = 10usize;
    let mut pts: Vec<[f64; 2]> = Vec::with_capacity(n + 2);
    pts.push([cx, 0.0]);
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let rad = radius_at(t, r_base, &r.profile).max(0.0);
        let z = t * r.length;
        pts.push([cx + rad, z]);
    }

    let mut out = vec![
        common::sketch_step(common::SKETCH_CREATE, json!({"plane": "XZ", "offset": common::round(cy)})),
        common::polygon(&pts),
        common::sketch_step("sketch.finish", json!({})),
        Step {
            command: "solid.revolve",
            params: json!({
                "sketch": common::sketch_ref(0),
                "axis": {"origin": [common::round(cx), common::round(cy), 0.0], "dir": [0.0, 0.0, 1.0]},
                "angle": 360.0,
                "operation": "new",
                "body_name": BODY_NAME,
            }),
            part: 0,
            creates: true,
        },
    ];

    // Cut shaft bore through base
    out.push(common::cylinder_step(
        0,
        false,
        BODY_NAME,
        [cx, cy, -OVERRUN],
        r.bore_diameter,
        base_t + 4.0 + 2.0 * OVERRUN,
        None,
        "cut",
    ));

    // Cut blade root pockets around the base
    if r.blade_cutouts > 0 {
        let cut_z1 = r.cutout_height.min(r.length * 0.65);
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::new(
                [cx + r_base * 0.35, cy - r.cutout_width * 0.5, -OVERRUN],
                [cx + r_base + OVERRUN, cy + r.cutout_width * 0.5, cut_z1],
            ),
            "cut",
        ));
        if r.blade_cutouts > 1 {
            // Note: pattern.circular on features or multiple boxes; cutting explicit rotated boxes is simple?
            // Let's cut via explicit rotated sketches or pattern.circular on a named Cutout feature!
            // Actually, solid.box supports "name" in timeline!
            // Let's name the cut feature and pattern it cleanly:
        }
    }

    // Replace the cutout block above cleanly so feature naming works for > 1 cutouts
    if r.blade_cutouts > 0 {
        out.pop();
        let cut_z1 = r.cutout_height.min(r.length * 0.65);
        out.push(Step {
            command: "solid.box",
            params: json!({
                "length": common::round(r_base * 0.65 + OVERRUN),
                "width": common::round(r.cutout_width),
                "height": common::round(cut_z1 + OVERRUN),
                "corner": [common::round(cx + r_base * 0.35), common::round(cy - r.cutout_width * 0.5), -OVERRUN],
                "operation": "cut",
                "targets": [BODY_NAME],
                "name": "BladeCutout",
            }),
            part: NO_BODY,
            creates: false,
        });
        if r.blade_cutouts > 1 {
            out.push(Step {
                command: "solid.pattern.circular",
                params: json!({
                    "features": ["BladeCutout"],
                    "axis": {"origin": [common::round(cx), common::round(cy), 0.0], "dir": [0.0, 0.0, 1.0]},
                    "count": r.blade_cutouts,
                    "angle": 360.0,
                }),
                part: NO_BODY,
                creates: false,
            });
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "profile": r.profile,
        "diameter_mm": r.diameter,
        "length_mm": r.length,
        "blade_cutouts": r.blade_cutouts,
        "print_orientation": "Print upright on its flat base (Z = 0).",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spinner_defaults() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.profile, "ogive");
        assert!(steps(&r, 0.0).len() >= 5);
    }
}
