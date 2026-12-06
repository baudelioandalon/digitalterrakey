const EARTH_RADIUS_KM: f64 = 6371.0088;

pub fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let lat1_r = lat1.to_radians();
    let lat2_r = lat2.to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1_r.cos() * lat2_r.cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).max(0.0).sqrt());
    EARTH_RADIUS_KM * c
}

/// Encodes (lat, lon, zoom) into a 60-bit Morton Quadkey supporting zoom 0..=30.
pub fn encode_quadkey(lat: f64, lon: f64, zoom: f64) -> u64 {
    let level = zoom.floor().clamp(0.0, 30.0) as u32;
    if level == 0 {
        return 0;
    }
    let clamped_lat = lat.clamp(-85.05112878, 85.05112878);
    let x_norm = ((lon + 180.0) / 360.0).clamp(0.0, 0.999_999_999_999);
    let sin_lat = clamped_lat.to_radians().sin();
    let y_norm = (0.5 - ((1.0 + sin_lat) / (1.0 - sin_lat)).ln() / (4.0 * std::f64::consts::PI))
        .clamp(0.0, 0.999_999_999_999);

    let scale = (1u64 << level) as f64;
    let tx = (x_norm * scale) as u32;
    let ty = (y_norm * scale) as u32;

    let mut quadkey: u64 = 0;
    for bit in (0..level).rev() {
        let bx = ((tx >> bit) & 1) as u64;
        let by = ((ty >> bit) & 1) as u64;
        quadkey = (quadkey << 2) | (by << 1) | bx;
    }
    quadkey
}
