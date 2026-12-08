//! What the junctions have: traffic lights and zebra crossings. OSM maps a junction's lights
//! as `highway=traffic_signals` nodes on its approaches (or on the junction itself), and a
//! crossing as a `highway=crossing` node or a footway across the road; the junction those
//! belong to gets them. Where OSM says nothing, a junction of two main roads gets lights (as
//! such junctions have in towns). The signal heads are not put where OSM drew its nodes but
//! where a road designer puts them: at the kerb of each arm traffic comes in by, at its stop
//! line, facing it (`crate::junction`), bound to the junction's light program.

use std::collections::{HashMap, HashSet};

use glam::DVec2;

use super::roads::RoadPlan;
use super::{Evidence, Options};

#[derive(Clone, Debug, Default)]
pub struct JunctionPlan {
    /// The network's nodes whose junction has lights.
    pub lights: Vec<usize>,
    /// How many of those OSM tagged (the rest: two main roads meeting).
    pub tagged: usize,
    /// Where footways cross the roads near junctions (world).
    pub crossings: Vec<DVec2>,
}

/// How far from a junction's node OSM's signal and crossing nodes are taken to be its own (m):
/// they stand on its approaches, before the stop line.
const REACH: f64 = 32.0;

/// The junctions' lights and crossings.
pub fn plan(ev: &Evidence, opt: &Options, roads: &RoadPlan) -> JunctionPlan {
    let net = &roads.net;
    let mut out = JunctionPlan::default();
    let deg: Vec<usize> = (0..net.nodes.len()).map(|n| net.degree(n)).collect();
    let junctions: Vec<usize> = (0..net.nodes.len()).filter(|n| deg[*n] >= 3).collect();
    // (merges and diverges are slip roads, roundabouts give way: neither has lights)
    let merges: HashSet<usize> = net.merges.iter().map(|m| m.node).collect();
    let round: HashSet<i64> = ev.osm.ways.iter().filter(|w| matches!(w.tag("junction"), "roundabout" | "circular")).map(|w| w.id).collect();
    let on_round: HashSet<usize> = net.streets.iter().filter(|s| s.ways.iter().any(|w| round.contains(w))).flat_map(|s| s.ends).collect();
    let can_light = |n: usize| !merges.contains(&n) && !on_round.contains(&n);
    let nearest = |p: DVec2| junctions.iter().map(|n| (*n, (net.nodes[*n] - p).length())).filter(|(_, d)| *d < REACH).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(n, _)| n);
    let mut lit: HashSet<usize> = HashSet::new();
    if opt.lights {
        for p in &ev.osm.points {
            let signals = p.tag("highway") == "traffic_signals" || (p.tag("highway") == "crossing" && p.tag("crossing") == "traffic_signals");
            if !signals {
                continue;
            }
            if let Some(n) = nearest(ev.world(p.at)).filter(|n| can_light(*n)) {
                lit.insert(n);
            }
        }
        out.tagged = lit.len();
        if opt.lights_major {
            for &n in &junctions {
                if lit.contains(&n) || !can_light(n) || deg[n] > 5 {
                    continue;
                }
                let mut main = 0;
                let mut street = 0;
                for s in net.streets.iter().filter(|s| s.ends.contains(&n)) {
                    let ends = s.ends.iter().filter(|e| **e == n).count();
                    match (s.class, s.link) {
                        (0, false) => main += ends,
                        (1, _) => street += ends,
                        _ => {}
                    }
                }
                if main >= 2 && main + street >= 3 {
                    lit.insert(n);
                }
            }
        }
    }
    let mut lights: Vec<usize> = lit.into_iter().collect();
    lights.sort_unstable();
    out.lights = lights;
    if opt.crossings {
        let mut pts: Vec<DVec2> = net.crossings.iter().map(|c| c.1).collect();
        for p in &ev.osm.points {
            if p.tag("highway") == "crossing" && !matches!(p.tag("crossing"), "no" | "informal" | "unmarked") {
                pts.push(ev.world(p.at));
            }
        }
        // (near a junction, and each once: a crossing drawn as a node on a footway that crosses)
        let mut seen: HashMap<(i64, i64), ()> = HashMap::new();
        for c in pts {
            if nearest(c).is_none() {
                continue;
            }
            if seen.insert(((c.x / 3.0).round() as i64, (c.y / 3.0).round() as i64), ()).is_none() {
                out.crossings.push(c);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street_model::{Network, Street};

    fn street(a: usize, b: usize, class: u8, nodes: &[DVec2]) -> Street {
        Street { ways: vec![], name: String::new(), class, oneway: false, median: 0.0, width: 7.0, sidewalk: [None, None], axis: vec![nodes[a], nodes[b]], ends: [a, b], link: false }
    }

    fn evidence(points: Vec<crate::mapgen::osm::Point>) -> Evidence {
        let georef = crate::geo::Georef::Local { at: DVec2::ZERO, lat: 50.0, lon: 10.0, rot: 0.0 };
        Evidence { osm: crate::mapgen::osm::OsmData { points, ..Default::default() }, georef, clip: (DVec2::splat(-1e6), DVec2::splat(1e6)), lidar: None }
    }

    #[test]
    fn two_main_roads_get_lights_and_a_side_street_does_not() {
        let nodes = vec![DVec2::ZERO, DVec2::new(100.0, 0.0), DVec2::new(-100.0, 0.0), DVec2::new(0.0, 100.0), DVec2::new(0.0, -100.0), DVec2::new(100.0, 100.0)];
        // node 0: a main road crossing a main road; node 1: the main road and a side street
        let net = Network { nodes: nodes.clone(), streets: vec![street(0, 1, 0, &nodes), street(0, 2, 0, &nodes), street(0, 3, 0, &nodes), street(0, 4, 1, &nodes), street(1, 5, 1, &nodes), street(1, 4, 1, &nodes)], ..Default::default() };
        let roads = RoadPlan { net, lanes: vec![], tracks: vec![], notes: vec![] };
        let opt = Options::default();
        let jp = plan(&evidence(vec![]), &opt, &roads);
        assert_eq!(jp.lights, vec![0]);
        assert_eq!(jp.tagged, 0);
        let off = Options { lights_major: false, ..Options::default() };
        assert!(plan(&evidence(vec![]), &off, &roads).lights.is_empty());
    }
}
