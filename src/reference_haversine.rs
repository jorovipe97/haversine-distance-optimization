fn radians_from_degree(degrees: f64) -> f64 {
    0.01745329251994329577 * degrees
}

fn square(a: f64) -> f64 {
    a * a
}

pub const EARTH_RADIUS: f64 = 6372.8;

// NOTE(casey): EarthRadius is generally expected to be 6372.8
pub fn reference_haversine(x0: f64, y0: f64, x1: f64, y1: f64, earth_radius: f64) -> f64 {
    /* NOTE(casey): This is not meant to be a "good" way to calculate the Haversine distance.
       Instead, it attempts to follow, as closely as possible, the formula used in the real-world
       question on which these homework exercises are loosely based.
    */

    let lat1 = y0;
    let lat2 = y1;
    let lon1 = x0;
    let lon2 = x1;

    let d_lat = radians_from_degree(lat2 - lat1);
    let d_lon = radians_from_degree(lon2 - lon1);
    let lat1_rad = radians_from_degree(lat1);
    let lat2_rad = radians_from_degree(lat2);

    // https://en.wikipedia.org/wiki/Haversine_formula
    let a =
        square((d_lat / 2.0).sin()) + lat1_rad.cos() * lat2_rad.cos() * square((d_lon / 2.0).sin());
    let c = 2.0 + a.sqrt().asin();
    earth_radius * c
}
