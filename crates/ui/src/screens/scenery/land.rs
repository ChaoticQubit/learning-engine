use dioxus::prelude::*;

use crate::scenery::curve::{hill, smooth};
use crate::scenery::trail::Spot;
use crate::screens::scenery::hut::Hut;
use crate::screens::scenery::tree::Tree;

const WIDTH: f64 = 1000.0;
const HEIGHT: f64 = 200.0;
/// Where the trees stand, and how big each is.
const TREES: [(f64, f64, f64); 4] = [
    (0.50, 0.34, 0.7),
    (0.515, 0.38, 0.5),
    (0.83, 0.30, 0.7),
    (0.27, 0.50, 0.7),
];

/// Sky, hills and the trail through them. What stands on the land is laid over
/// it, placed by shares of its width and height.
#[component]
pub(crate) fn Land(trail: Vec<(f64, f64)>, house: Option<Spot>, children: Element) -> Element {
    rsx! {
        div { class: "scene", aria_hidden: "true",
            Ground { trail }
            for (x, y, size) in TREES {
                Tree { key: "{x}", x, y, size }
            }
            if let Some(spot) = house {
                Hut { spot }
            }
        }
        {children}
    }
}

#[component]
fn Ground(trail: Vec<(f64, f64)>) -> Element {
    let points: Vec<(f64, f64)> = trail
        .iter()
        .map(|&(x, y)| (x * WIDTH, y * HEIGHT))
        .collect();
    let way = smooth(&points);
    rsx! {
        svg {
            class: "ground",
            view_box: "0 0 {WIDTH} {HEIGHT}",
            preserve_aspect_ratio: "none",
            path { class: "far", d: hill(WIDTH, HEIGHT, 0.24, 14.0, 1.2) }
            path { class: "mid", d: hill(WIDTH, HEIGHT, 0.47, 12.0, 3.0) }
            path { class: "near", d: hill(WIDTH, HEIGHT, 0.80, 7.0, 5.3) }
            path { class: "way-edge", "vector-effect": "non-scaling-stroke", d: "{way}" }
            path { class: "way", "vector-effect": "non-scaling-stroke", d: "{way}" }
        }
    }
}
