use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;
use std::net::IpAddr;
use std::sync::Arc;
use utoipa::ToSchema;

const COARSE_PRECISION_KM: f64 = 11.1;
const MMDB_METADATA_MARKER: &[u8] = b"\xab\xcd\xefMaxMind.com";

/// Coarse, zero-PII city-level geolocation quantized to ~0.1 deg (~11.1 km)
/// and indexed at Morton Quadkey zoom level 9.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct IpGeoCoarseLocation {
    pub approx_city: Option<String>,
    pub approx_country: Option<String>,
    pub approx_lat: f64,
    pub approx_lon: f64,
    pub quadkey_z9: u64,
    pub precision_km: f64,
}

/// Runtime status of the offline RAM-backed MMDB reader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct MmdbStatus {
    pub loaded: bool,
    pub database_type: Option<String>,
}

/// Offline, zero-PII MaxMind DB locator held entirely in RAM.
///
/// Raw IP addresses are never stored, never included in `Debug` output, and never
/// emitted to logs. After computing the rotating `ip_window_hash` and optional
/// coarse city location, the IP address is immediately discarded.
#[derive(Clone)]
pub struct OfflineMmdbLocator {
    reader: Option<Arc<maxminddb::Reader<Vec<u8>>>>,
    trusted_proxies: HashSet<IpAddr>,
    database_type: Option<String>,
}

impl fmt::Debug for OfflineMmdbLocator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OfflineMmdbLocator")
            .field("loaded", &self.reader.is_some())
            .field("database_type", &self.database_type)
            .field("trusted_proxy_count", &self.trusted_proxies.len())
            .finish()
    }
}

impl OfflineMmdbLocator {
    /// Creates an empty locator that hashes client IPs per minute window without
    /// performing geolocation lookups.
    pub fn empty(trusted_proxies: Vec<IpAddr>) -> Self {
        Self {
            reader: None,
            trusted_proxies: trusted_proxies
                .into_iter()
                .map(|ip| ip.to_canonical())
                .collect(),
            database_type: None,
        }
    }

    /// Loads an MMDB database file once into RAM at startup.
    ///
    /// When `path` is `None` or blank, returns an empty locator.
    pub fn from_path(path: Option<&str>, trusted_proxies: Vec<IpAddr>) -> Result<Self, String> {
        let Some(raw_path) = path.map(str::trim).filter(|p| !p.is_empty()) else {
            return Ok(Self::empty(trusted_proxies));
        };
        let bytes = std::fs::read(raw_path)
            .map_err(|e| format!("failed to read MMDB file '{raw_path}': {e}"))?;
        Self::from_bytes(bytes, trusted_proxies)
    }

    /// Constructs an offline locator directly from in-memory MMDB bytes.
    pub fn from_bytes(bytes: Vec<u8>, trusted_proxies: Vec<IpAddr>) -> Result<Self, String> {
        let reader = maxminddb::Reader::from_source(bytes)
            .map_err(|e| format!("failed to parse MMDB database: {e}"))?;
        let database_type = Some(reader.metadata().database_type.clone());
        Ok(Self {
            reader: Some(Arc::new(reader)),
            trusted_proxies: trusted_proxies
                .into_iter()
                .map(|ip| ip.to_canonical())
                .collect(),
            database_type,
        })
    }

    /// Returns whether an MMDB database is loaded in RAM and its database type.
    pub fn status(&self) -> MmdbStatus {
        MmdbStatus {
            loaded: self.reader.is_some(),
            database_type: self.database_type.clone(),
        }
    }

    /// Extracts the effective client IP using trusted-proxy validation.
    ///
    /// Forwarding headers (`X-Forwarded-For`, `CF-Connecting-IP`) are only
    /// consulted when `peer_ip` (canonicalized for IPv4-mapped IPv6) belongs to
    /// `trusted_proxies`. `X-Forwarded-For` is traversed right-to-left (reverse
    /// proxies append on the right, leaving client-controlled prefixes on the
    /// left), returning the right-most valid IP not in `trusted_proxies`.
    /// `CF-Connecting-IP` is consulted only when `X-Forwarded-For` yields no
    /// untrusted IP, preventing header spoofing behind non-Cloudflare proxies.
    pub fn extract_client_ip(
        &self,
        peer_ip: Option<IpAddr>,
        headers: &HeaderMap,
    ) -> Option<IpAddr> {
        let peer = peer_ip?.to_canonical();
        if !self.trusted_proxies.contains(&peer) {
            return Some(peer);
        }

        let xff_values: Vec<&axum::http::HeaderValue> =
            headers.get_all("x-forwarded-for").iter().collect();
        let mut leftmost_trusted: Option<IpAddr> = None;

        for header_val in xff_values.into_iter().rev() {
            let Ok(raw) = header_val.to_str() else {
                continue;
            };
            for candidate in raw.split(',').rev() {
                if let Ok(ip) = candidate.trim().parse::<IpAddr>() {
                    let canonical = ip.to_canonical();
                    if !self.trusted_proxies.contains(&canonical) {
                        return Some(canonical);
                    }
                    leftmost_trusted = Some(canonical);
                }
            }
        }

        if let Some(cf_ip) = headers
            .get("cf-connecting-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.trim().parse::<IpAddr>().ok())
            .map(|ip| ip.to_canonical())
            .filter(|ip| !self.trusted_proxies.contains(ip))
        {
            return Some(cf_ip);
        }

        Some(leftmost_trusted.unwrap_or(peer))
    }

    /// Computes the rotating `ip_window_hash` (`BLAKE3("IP_WIN" || window_min || ip_bytes)`)
    /// and resolves a coarse, ~0.1-degree quantized city location in RAM without
    /// retaining or logging the IP address.
    pub fn resolve_and_discard(
        &self,
        ip: Option<IpAddr>,
        window_minute: i64,
    ) -> (String, Option<IpGeoCoarseLocation>) {
        let canonical_ip = ip.map(|ip| ip.to_canonical());
        let ip_window_hash = compute_ip_window_hash(canonical_ip, window_minute);
        let (Some(addr), Some(reader)) = (canonical_ip, self.reader.as_ref()) else {
            return (ip_window_hash, None);
        };

        let lookup = match reader.lookup(addr) {
            Ok(res) => res,
            Err(err) => {
                tracing::debug!(error = %err, "MMDB lookup failed");
                return (ip_window_hash, None);
            }
        };

        let city = match lookup.decode::<maxminddb::geoip2::City>() {
            Ok(Some(city)) => city,
            Ok(None) => return (ip_window_hash, None),
            Err(err) => {
                tracing::debug!(error = %err, "MMDB city decode failed");
                return (ip_window_hash, None);
            }
        };

        let (Some(lat), Some(lon)) = (city.location.latitude, city.location.longitude) else {
            return (ip_window_hash, None);
        };
        if !lat.is_finite() || !lon.is_finite() {
            return (ip_window_hash, None);
        }

        let approx_lat = quantize_coarse_deg(lat);
        let approx_lon = quantize_coarse_deg(lon);
        let quadkey_z9 = digitalterrakey_wave::encode_quadkey(approx_lat, approx_lon, 9.0);

        let approx_city = city
            .city
            .names
            .english
            .or(city.city.names.spanish)
            .map(str::to_owned);
        let approx_country = city
            .country
            .iso_code
            .or(city.country.names.english)
            .map(str::to_owned);

        (
            ip_window_hash,
            Some(IpGeoCoarseLocation {
                approx_city,
                approx_country,
                approx_lat,
                approx_lon,
                quadkey_z9,
                precision_km: COARSE_PRECISION_KM,
            }),
        )
    }
}

/// Quantizes a coordinate to ~0.1 deg (~11.1 km) and normalizes `-0.0` to `0.0`.
pub(crate) fn quantize_coarse_deg(v: f64) -> f64 {
    let rounded = (v * 10.0).round() / 10.0;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

fn compute_ip_window_hash(ip: Option<IpAddr>, window_minute: i64) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"IP_WIN");
    hasher.update(&window_minute.to_be_bytes());
    match ip.map(|ip| ip.to_canonical()) {
        Some(IpAddr::V4(v4)) => {
            hasher.update(&[4u8]);
            hasher.update(&v4.octets());
        }
        Some(IpAddr::V6(v6)) => {
            hasher.update(&[6u8]);
            hasher.update(&v6.octets());
        }
        None => {
            hasher.update(&[0u8]);
        }
    }
    hasher.finalize().to_hex().to_string()
}

/// Builds a genuine, spec-compliant MaxMind DB v2 binary buffer in RAM for tests.
///
/// Each entry is `(ip_or_cidr, city_name, country_iso, latitude, longitude)`.
pub fn build_test_city_mmdb(entries: &[(&str, &str, &str, f64, f64)]) -> Vec<u8> {
    #[derive(Clone, Copy)]
    enum Child {
        Empty,
        Node(usize),
        Data(usize),
    }

    let mut nodes: Vec<[Child; 2]> = vec![[Child::Empty, Child::Empty]];
    let mut data_section: Vec<u8> = Vec::new();

    for &(cidr, city_name, country_iso, lat, lon) in entries {
        let data_offset = data_section.len();
        encode_city_record(&mut data_section, city_name, country_iso, lat, lon);

        let (bits, prefix_len) = parse_ip_or_cidr(cidr);
        if prefix_len == 0 {
            nodes[0] = [Child::Data(data_offset), Child::Data(data_offset)];
            continue;
        }

        let mut cur = 0usize;
        for depth in 0..prefix_len {
            let bit = ((bits >> (127 - depth)) & 1) as usize;
            if depth + 1 == prefix_len {
                nodes[cur][bit] = Child::Data(data_offset);
            } else {
                match nodes[cur][bit] {
                    Child::Node(next) => cur = next,
                    existing @ (Child::Empty | Child::Data(_)) => {
                        let next = nodes.len();
                        nodes.push([existing, existing]);
                        nodes[cur][bit] = Child::Node(next);
                        cur = next;
                    }
                }
            }
        }
    }

    let node_count = nodes.len() as u32;
    let mut out = Vec::with_capacity(nodes.len() * 8 + 16 + data_section.len() + 256);
    for [left, right] in &nodes {
        for child in [left, right] {
            let record_val: u32 = match *child {
                Child::Empty => node_count,
                Child::Node(idx) => idx as u32,
                Child::Data(offset) => node_count + 16 + offset as u32,
            };
            out.extend_from_slice(&record_val.to_be_bytes());
        }
    }

    // 16-byte null separator between search tree and data section.
    out.extend_from_slice(&[0u8; 16]);
    out.extend_from_slice(&data_section);
    out.extend_from_slice(MMDB_METADATA_MARKER);
    encode_metadata(&mut out, node_count);
    out
}

fn parse_ip_or_cidr(spec: &str) -> (u128, usize) {
    if let Some((ip_str, prefix_str)) = spec.split_once('/') {
        let ip: IpAddr = ip_str.trim().parse().expect("valid IP in test CIDR");
        let prefix: usize = prefix_str.trim().parse().expect("valid prefix in test CIDR");
        match ip {
            IpAddr::V4(v4) => {
                assert!(prefix <= 32, "invalid IPv4 prefix length {prefix}");
                let raw = u32::from(v4);
                let masked = if prefix == 0 {
                    0
                } else {
                    raw & (u32::MAX << (32 - prefix))
                };
                (u128::from(masked), 96 + prefix)
            }
            IpAddr::V6(v6) => {
                assert!(prefix <= 128, "invalid IPv6 prefix length {prefix}");
                let raw = u128::from(v6);
                let masked = if prefix == 0 {
                    0
                } else {
                    raw & (u128::MAX << (128 - prefix))
                };
                (masked, prefix)
            }
        }
    } else {
        let ip: IpAddr = spec.trim().parse().expect("valid IP in test entry");
        match ip {
            IpAddr::V4(v4) => (u128::from(u32::from(v4)), 128),
            IpAddr::V6(v6) => (u128::from(v6), 128),
        }
    }
}

fn encode_city_record(
    buf: &mut Vec<u8>,
    city_name: &str,
    country_iso: &str,
    lat: f64,
    lon: f64,
) {
    let has_city = !city_name.is_empty();
    let has_country = !country_iso.is_empty();
    let top_fields = 1 + usize::from(has_city) + usize::from(has_country);
    mmdb_encode_map_header(buf, top_fields);

    if has_city {
        mmdb_encode_str(buf, "city");
        mmdb_encode_map_header(buf, 1);
        mmdb_encode_str(buf, "names");
        mmdb_encode_map_header(buf, 1);
        mmdb_encode_str(buf, "en");
        mmdb_encode_str(buf, city_name);
    }

    if has_country {
        mmdb_encode_str(buf, "country");
        mmdb_encode_map_header(buf, 2);
        mmdb_encode_str(buf, "iso_code");
        mmdb_encode_str(buf, country_iso);
        mmdb_encode_str(buf, "names");
        mmdb_encode_map_header(buf, 1);
        mmdb_encode_str(buf, "en");
        mmdb_encode_str(buf, country_iso);
    }

    mmdb_encode_str(buf, "location");
    mmdb_encode_map_header(buf, 2);
    mmdb_encode_str(buf, "latitude");
    mmdb_encode_double(buf, lat);
    mmdb_encode_str(buf, "longitude");
    mmdb_encode_double(buf, lon);
}

fn encode_metadata(buf: &mut Vec<u8>, node_count: u32) {
    mmdb_encode_map_header(buf, 9);

    mmdb_encode_str(buf, "binary_format_major_version");
    mmdb_encode_uint16(buf, 2);

    mmdb_encode_str(buf, "binary_format_minor_version");
    mmdb_encode_uint16(buf, 0);

    mmdb_encode_str(buf, "build_epoch");
    mmdb_encode_uint64(buf, 1_700_000_000);

    mmdb_encode_str(buf, "database_type");
    mmdb_encode_str(buf, "GeoIP2-City");

    mmdb_encode_str(buf, "description");
    mmdb_encode_map_header(buf, 1);
    mmdb_encode_str(buf, "en");
    mmdb_encode_str(buf, "DigitalTerraKey Test City MMDB");

    mmdb_encode_str(buf, "ip_version");
    mmdb_encode_uint16(buf, 6);

    mmdb_encode_str(buf, "languages");
    mmdb_encode_array_header(buf, 1);
    mmdb_encode_str(buf, "en");

    mmdb_encode_str(buf, "node_count");
    mmdb_encode_uint32(buf, node_count);

    mmdb_encode_str(buf, "record_size");
    mmdb_encode_uint16(buf, 32);
}

fn mmdb_encode_type_and_size(buf: &mut Vec<u8>, type_num: u8, size: usize) {
    let size_ctrl = if size < 29 {
        size as u8
    } else if size < 285 {
        29
    } else {
        30
    };

    if type_num < 8 {
        buf.push((type_num << 5) | size_ctrl);
    } else {
        buf.push(size_ctrl);
        buf.push(type_num - 7);
    }

    if (29..285).contains(&size) {
        buf.push((size - 29) as u8);
    } else if size >= 285 {
        assert!(size < 65_821, "test MMDB payload too large");
        buf.extend_from_slice(&((size - 285) as u16).to_be_bytes());
    }
}

fn mmdb_encode_str(buf: &mut Vec<u8>, s: &str) {
    mmdb_encode_type_and_size(buf, 2, s.len());
    buf.extend_from_slice(s.as_bytes());
}

fn mmdb_encode_double(buf: &mut Vec<u8>, val: f64) {
    mmdb_encode_type_and_size(buf, 3, 8);
    buf.extend_from_slice(&val.to_be_bytes());
}

fn mmdb_encode_uint_bytes(buf: &mut Vec<u8>, type_num: u8, be_bytes: &[u8]) {
    let first_non_zero = be_bytes.iter().position(|&b| b != 0).unwrap_or(be_bytes.len());
    let minimal = &be_bytes[first_non_zero..];
    mmdb_encode_type_and_size(buf, type_num, minimal.len());
    buf.extend_from_slice(minimal);
}

fn mmdb_encode_uint16(buf: &mut Vec<u8>, val: u16) {
    mmdb_encode_uint_bytes(buf, 5, &val.to_be_bytes());
}

fn mmdb_encode_uint32(buf: &mut Vec<u8>, val: u32) {
    mmdb_encode_uint_bytes(buf, 6, &val.to_be_bytes());
}

fn mmdb_encode_uint64(buf: &mut Vec<u8>, val: u64) {
    mmdb_encode_uint_bytes(buf, 9, &val.to_be_bytes());
}

fn mmdb_encode_map_header(buf: &mut Vec<u8>, entries: usize) {
    mmdb_encode_type_and_size(buf, 7, entries);
}

fn mmdb_encode_array_header(buf: &mut Vec<u8>, len: usize) {
    mmdb_encode_type_and_size(buf, 11, len);
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};
    use std::net::IpAddr;

    #[test]
    fn mmdb_resolves_city_quantizes_coordinates_and_never_retains_ip() {
        let mmdb_bytes = build_test_city_mmdb(&[(
            "203.0.113.42",
            "Guadalajara",
            "MX",
            20.6667,
            -103.3333,
        )]);
        // Verify generated buffer passes maxminddb's own strict structural verifier.
        maxminddb::Reader::from_source(mmdb_bytes.clone())
            .expect("valid reader")
            .verify()
            .expect("strict MMDB verification");

        let locator = OfflineMmdbLocator::from_bytes(mmdb_bytes, vec![]).expect("valid test mmdb");
        assert_eq!(
            locator.status(),
            MmdbStatus {
                loaded: true,
                database_type: Some("GeoIP2-City".to_string()),
            }
        );

        let ip: IpAddr = "203.0.113.42".parse().unwrap();
        let (hash_min1, loc) = locator.resolve_and_discard(Some(ip), 28_333_333);
        let (hash_min2, _) = locator.resolve_and_discard(Some(ip), 28_333_334);

        assert_eq!(hash_min1.len(), 64);
        assert!(hash_min1.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(
            hash_min1, hash_min2,
            "ip_window_hash must rotate across minutes"
        );
        assert!(!hash_min1.contains("203.0.113.42"));

        let loc = loc.expect("Guadalajara city resolved");
        assert_eq!(loc.approx_city.as_deref(), Some("Guadalajara"));
        assert_eq!(loc.approx_country.as_deref(), Some("MX"));
        assert!((loc.approx_lat - 20.7).abs() < 1e-9);
        assert!((loc.approx_lon - (-103.3)).abs() < 1e-9);
        assert!((loc.precision_km - 11.1).abs() < 1e-9);
        assert_eq!(
            loc.quadkey_z9,
            digitalterrakey_wave::encode_quadkey(20.7, -103.3, 9.0)
        );

        let loc_dbg = format!("{loc:?}");
        let locator_dbg = format!("{locator:?}");
        assert!(!loc_dbg.contains("203.0.113.42"));
        assert!(!locator_dbg.contains("203.0.113.42"));
    }

    #[test]
    fn trusted_proxies_guards_against_forwarded_for_spoofing() {
        let trusted_proxy: IpAddr = "10.0.0.1".parse().unwrap();
        let untrusted_peer: IpAddr = "198.51.100.77".parse().unwrap();
        let spoofed_ip: IpAddr = "203.0.113.42".parse().unwrap();

        let locator = OfflineMmdbLocator::empty(vec![trusted_proxy]);
        let locator_dbg = format!("{locator:?}");
        assert!(!locator_dbg.contains("10.0.0.1"));

        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.42, 10.0.0.1"),
        );

        // Untrusted peer must ignore X-Forwarded-For and return peer IP
        assert_eq!(
            locator.extract_client_ip(Some(untrusted_peer), &headers),
            Some(untrusted_peer)
        );

        // Missing peer IP must not trust forwarding headers
        assert_eq!(locator.extract_client_ip(None, &headers), None);

        // Trusted peer accepts right-most non-proxy X-Forwarded-For
        assert_eq!(
            locator.extract_client_ip(Some(trusted_proxy), &headers),
            Some(spoofed_ip)
        );

        // Trusted peer defeats spoofed left-most X-Forwarded-For prefix and resolves right-most untrusted IP
        let mut spoof_prefix_headers = HeaderMap::new();
        spoof_prefix_headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.250, 203.0.113.42, 10.0.0.1"),
        );
        assert_eq!(
            locator.extract_client_ip(Some(trusted_proxy), &spoof_prefix_headers),
            Some(spoofed_ip)
        );

        // Multiple X-Forwarded-For headers are also traversed right-to-left
        let mut multi_headers = HeaderMap::new();
        multi_headers.append(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.250"),
        );
        multi_headers.append(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.42, 10.0.0.1"),
        );
        assert_eq!(
            locator.extract_client_ip(Some(trusted_proxy), &multi_headers),
            Some(spoofed_ip)
        );

        // Trusted peer prefers right-most untrusted X-Forwarded-For over spoofable CF-Connecting-IP
        let mut cf_and_xff_headers = HeaderMap::new();
        cf_and_xff_headers.insert("cf-connecting-ip", HeaderValue::from_static("203.0.113.99"));
        cf_and_xff_headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.42, 10.0.0.1"),
        );
        assert_eq!(
            locator.extract_client_ip(Some(trusted_proxy), &cf_and_xff_headers),
            Some(spoofed_ip)
        );

        // Trusted peer falls back to CF-Connecting-IP when X-Forwarded-For has no untrusted IP
        let mut cf_only_headers = HeaderMap::new();
        cf_only_headers.insert("cf-connecting-ip", HeaderValue::from_static("203.0.113.99"));
        assert_eq!(
            locator.extract_client_ip(Some(trusted_proxy), &cf_only_headers),
            Some("203.0.113.99".parse().unwrap())
        );

        let mut cf_trusted_xff_headers = HeaderMap::new();
        cf_trusted_xff_headers.insert("cf-connecting-ip", HeaderValue::from_static("203.0.113.99"));
        cf_trusted_xff_headers.insert("x-forwarded-for", HeaderValue::from_static("10.0.0.1"));
        assert_eq!(
            locator.extract_client_ip(Some(trusted_proxy), &cf_trusted_xff_headers),
            Some("203.0.113.99".parse().unwrap())
        );
    }

    #[test]
    fn ipv4_mapped_ipv6_canonicalization_matches_trusted_proxy_hash_and_mmdb() {
        let mmdb_bytes = build_test_city_mmdb(&[(
            "203.0.113.0/24",
            "Guadalajara",
            "MX",
            20.6667,
            -103.3333,
        )]);
        let trusted_v4: IpAddr = "10.0.0.1".parse().unwrap();
        let mapped_trusted_proxy: IpAddr = "::ffff:10.0.0.1".parse().unwrap();
        let canonical_client: IpAddr = "203.0.113.42".parse().unwrap();
        let mapped_client: IpAddr = "::ffff:203.0.113.42".parse().unwrap();

        let locator = OfflineMmdbLocator::from_bytes(mmdb_bytes, vec![trusted_v4]).unwrap();

        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.250, ::ffff:203.0.113.42, ::ffff:10.0.0.1"),
        );
        assert_eq!(
            locator.extract_client_ip(Some(mapped_trusted_proxy), &headers),
            Some(canonical_client)
        );

        // Also when trusted_proxies was configured as ::ffff:10.0.0.2, canonical IPv4 peer 10.0.0.2 matches
        let mapped_cfg_locator =
            OfflineMmdbLocator::empty(vec!["::ffff:10.0.0.2".parse().unwrap()]);
        let mut mapped_cfg_headers = HeaderMap::new();
        mapped_cfg_headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.250, 203.0.113.42, 10.0.0.2"),
        );
        assert_eq!(
            mapped_cfg_locator
                .extract_client_ip(Some("10.0.0.2".parse().unwrap()), &mapped_cfg_headers),
            Some(canonical_client)
        );

        // Untrusted IPv4-mapped IPv6 peer returns canonical IPv4
        assert_eq!(
            locator.extract_client_ip(Some("::ffff:198.51.100.77".parse().unwrap()), &headers),
            Some("198.51.100.77".parse().unwrap())
        );

        // ip_window_hash must be identical for IPv4 and ::ffff:IPv4
        assert_eq!(
            compute_ip_window_hash(Some(mapped_client), 42),
            compute_ip_window_hash(Some(canonical_client), 42)
        );

        // resolve_and_discard resolves MMDB city and matches ip_window_hash for ::ffff:203.0.113.42
        let (mapped_hash, mapped_loc) = locator.resolve_and_discard(Some(mapped_client), 42);
        let (v4_hash, v4_loc) = locator.resolve_and_discard(Some(canonical_client), 42);
        assert_eq!(mapped_hash, v4_hash);
        let mapped_loc = mapped_loc.expect("IPv4-mapped IPv6 must resolve city in MMDB");
        assert_eq!(Some(mapped_loc), v4_loc);
    }

    #[test]
    fn empty_mmdb_locator_hashes_ip_and_returns_none_geo() {
        let locator = OfflineMmdbLocator::empty(vec![]);
        assert_eq!(
            locator.status(),
            MmdbStatus {
                loaded: false,
                database_type: None,
            }
        );

        let ip: IpAddr = "203.0.113.42".parse().unwrap();
        let (hash, loc) = locator.resolve_and_discard(Some(ip), 42);
        assert_eq!(hash.len(), 64);
        assert!(hash.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(loc.is_none());

        let (none_hash, none_loc) = locator.resolve_and_discard(None, 42);
        assert_eq!(none_hash.len(), 64);
        assert_ne!(hash, none_hash);
        assert!(none_loc.is_none());
    }

    #[test]
    fn from_path_and_cidr_and_ipv6_entries_work_in_ram() {
        let mmdb_bytes = build_test_city_mmdb(&[
            ("203.0.113.0/24", "Guadalajara", "MX", 20.6667, -103.3333),
            ("2001:db8:1::/48", "Tokyo", "JP", 35.6762, 139.6503),
        ]);
        maxminddb::Reader::from_source(mmdb_bytes.clone())
            .expect("valid multi-entry reader")
            .verify()
            .expect("strict MMDB verification");

        let tmp_path = std::env::temp_dir().join(format!(
            "dtk-test-mmdb-{}.mmdb",
            uuid::Uuid::new_v4()
        ));
        std::fs::write(&tmp_path, &mmdb_bytes).unwrap();

        let locator = OfflineMmdbLocator::from_path(tmp_path.to_str(), vec![])
            .expect("load mmdb from path");
        let _ = std::fs::remove_file(&tmp_path);

        let (_, v4_loc) = locator.resolve_and_discard(Some("203.0.113.199".parse().unwrap()), 100);
        let v4_loc = v4_loc.expect("CIDR v4 match");
        assert_eq!(v4_loc.approx_city.as_deref(), Some("Guadalajara"));
        assert_eq!(v4_loc.approx_country.as_deref(), Some("MX"));

        let (_, v6_loc) = locator.resolve_and_discard(Some("2001:db8:1::42".parse().unwrap()), 100);
        let v6_loc = v6_loc.expect("CIDR v6 match");
        assert_eq!(v6_loc.approx_city.as_deref(), Some("Tokyo"));
        assert_eq!(v6_loc.approx_country.as_deref(), Some("JP"));
        assert!((v6_loc.approx_lat - 35.7).abs() < 1e-9);
        assert!((v6_loc.approx_lon - 139.7).abs() < 1e-9);

        let (_, miss_loc) = locator.resolve_and_discard(Some("198.51.100.1".parse().unwrap()), 100);
        assert!(miss_loc.is_none());

        // None / blank path returns empty locator
        let empty = OfflineMmdbLocator::from_path(None, vec![]).unwrap();
        assert!(!empty.status().loaded);
    }
}
