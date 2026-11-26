use std::{
    env,
    ffi::OsString,
    io,
    net::{Ipv4Addr, SocketAddrV4},
    path::PathBuf,
};

use zeroize::Zeroizing;

use crate::{hap, management::Admin};

pub(crate) const MANAGEMENT_PORT: &str = "HOMEFERRY_PORT";
pub(crate) const MANAGEMENT_IP: &str = "HOMEFERRY_BIND_IP";
const ADMIN_USER: &str = "HOMEFERRY_ADMIN_USER";
const ADMIN_PASSWORD: &str = "HOMEFERRY_ADMIN_PASSWORD";
pub(crate) const HAP_ADDRESS: &str = "HOMEFERRY_HAP_ADDRESS";
pub(crate) const HAP_PORT: &str = "HOMEFERRY_HAP_PORT";
const HAP_CONFIG: &str = "HOMEFERRY_HAP_CONFIG";
const HAP_CODE: &str = "HOMEFERRY_HAP_SETUP_CODE";
const HAP_CODE_FILE: &str = "HOMEFERRY_HAP_SETUP_CODE_FILE";
const HAP_ADVERTISE: &str = "HOMEFERRY_HAP_ADVERTISE";
const HAP_LIVE: &str = "HOMEFERRY_HAP_LIVE";
const HAP_SWITCH_NAME: &str = "HOMEFERRY_HAP_SWITCH_NAME";
const HAP_SECOND_SWITCH: &str = "HOMEFERRY_HAP_SECOND_SWITCH";
const HAP_SPEC_URL: &str = "HOMEFERRY_HAP_SPEC_URL";
const HAP_OPTIONS: [&str; 6] = [
    HAP_PORT,
    HAP_ADVERTISE,
    HAP_LIVE,
    HAP_SWITCH_NAME,
    HAP_SECOND_SWITCH,
    HAP_SPEC_URL,
];

pub(crate) struct Settings {
    pub(crate) management_address: SocketAddrV4,
    pub(crate) admin: Option<Admin>,
    pub(crate) hap: Option<(hap::Settings, Option<Zeroizing<String>>)>,
}

impl Settings {
    pub(crate) fn from_env() -> io::Result<Self> {
        Self::load(|name| env::var_os(name))
    }

    fn load(mut read: impl FnMut(&str) -> Option<OsString>) -> io::Result<Self> {
        let port = parse_port(
            text(read(MANAGEMENT_PORT), MANAGEMENT_PORT)?,
            MANAGEMENT_PORT,
            8080,
            1,
        )?;
        let bind_ip = text(read(MANAGEMENT_IP), MANAGEMENT_IP)?
            .map(|value| {
                value.parse::<Ipv4Addr>().ok()
                    .filter(|ip| ip.is_loopback() || ip.is_private() || ip.is_link_local())
                    .ok_or_else(|| invalid(format!("{MANAGEMENT_IP} must be a specific loopback, private, or link-local IPv4 address.")))
            })
            .transpose()?
            .unwrap_or(Ipv4Addr::LOCALHOST);
        let admin = read_admin(&mut read, bind_ip)?;
        let hap = if let Some(path) = read(HAP_CONFIG) {
            if let Some(name) = std::iter::once(HAP_ADDRESS)
                .chain(HAP_OPTIONS)
                .find(|name| read(name).is_some())
            {
                return Err(invalid(format!(
                    "{name} and {HAP_CONFIG} cannot be used together. Choose environment settings or the legacy JSON file."
                )));
            }
            Some((
                read_hap_settings(PathBuf::from(path))?,
                setup_code(&mut read, false)?,
            ))
        } else if let Some(settings) = hap_from_env(&mut read)? {
            Some((settings, setup_code(&mut read, true)?))
        } else {
            None
        };
        Ok(Self {
            management_address: SocketAddrV4::new(bind_ip, port),
            admin,
            hap,
        })
    }
}

fn read_admin(
    read: &mut impl FnMut(&str) -> Option<OsString>,
    bind_ip: Ipv4Addr,
) -> io::Result<Option<Admin>> {
    match (read(ADMIN_USER), read(ADMIN_PASSWORD)) {
        (None, None) if bind_ip.is_loopback() => Ok(None),
        (Some(user), Some(password)) => {
            let user = user
                .into_string()
                .map_err(|_| invalid(format!("{ADMIN_USER} must be valid UTF-8.")))?;
            let password = Zeroizing::new(
                password
                    .into_string()
                    .map_err(|_| invalid(format!("{ADMIN_PASSWORD} must be valid UTF-8.")))?,
            );
            if !(1..=64).contains(&user.len())
                || !user
                    .bytes()
                    .all(|byte| byte.is_ascii_graphic() && byte != b':')
            {
                return Err(invalid(format!(
                    "{ADMIN_USER} must contain 1 to 64 printable ASCII characters without spaces or colons."
                )));
            }
            if !(1..=256).contains(&password.len())
                || password.trim().is_empty()
                || password.chars().any(char::is_control)
            {
                return Err(invalid(format!(
                    "{ADMIN_PASSWORD} must contain 1 to 256 bytes of text without control characters."
                )));
            }
            Ok(Some(Admin::new(&user, &password)))
        }
        _ => Err(invalid(format!(
            "Set both {ADMIN_USER} and {ADMIN_PASSWORD} to enable management login. A non-loopback {MANAGEMENT_IP} requires login."
        ))),
    }
}

fn hap_from_env(
    read: &mut impl FnMut(&str) -> Option<OsString>,
) -> io::Result<Option<hap::Settings>> {
    let address = text(read(HAP_ADDRESS), HAP_ADDRESS)?;
    let values = HAP_OPTIONS.map(read);
    let Some(address) = address else {
        if let Some(name) = HAP_OPTIONS
            .into_iter()
            .zip(values)
            .find_map(|(name, value)| value.map(|_| name))
        {
            return Err(invalid(format!(
                "{name} requires {HAP_ADDRESS}. Set it to an IPv4 address assigned to this machine."
            )));
        }
        return Ok(None);
    };
    let [port, advertise, live, switch_name, second_switch, spec_url] = values;
    let advertise = parse_bool(text(advertise, HAP_ADVERTISE)?, HAP_ADVERTISE, true)?;
    let address = address.parse::<Ipv4Addr>().ok()
        .filter(|ip| ip.is_private() || ip.is_link_local() || (!advertise && ip.is_loopback()))
        .ok_or_else(|| invalid(format!("{HAP_ADDRESS} must be a private or link-local IPv4 address. For loopback testing, set {HAP_ADVERTISE}=false.")))?;
    let defaults = hap::Settings::default();
    Ok(Some(hap::Settings {
        address,
        port: parse_port(text(port, HAP_PORT)?, HAP_PORT, defaults.port, 0)?,
        advertise,
        live: parse_bool(text(live, HAP_LIVE)?, HAP_LIVE, true)?,
        switch_name: text(switch_name, HAP_SWITCH_NAME)?.unwrap_or(defaults.switch_name),
        second_switch: parse_bool(
            text(second_switch, HAP_SECOND_SWITCH)?,
            HAP_SECOND_SWITCH,
            false,
        )?,
        spec_url: text(spec_url, HAP_SPEC_URL)?
            .map(|value| {
                value
                    .parse()
                    .map_err(|_| invalid(format!("{HAP_SPEC_URL} must be an absolute HTTPS URL.")))
            })
            .transpose()?,
    }))
}

fn text(value: Option<OsString>, name: &str) -> io::Result<Option<String>> {
    value
        .map(|value| {
            value
                .into_string()
                .map_err(|_| invalid(format!("{name} must be valid Unicode text.")))
        })
        .transpose()
}

fn parse_bool(value: Option<String>, name: &str, default: bool) -> io::Result<bool> {
    match value.as_deref() {
        None => Ok(default),
        Some("true") => Ok(true),
        Some("false") => Ok(false),
        Some(_) => Err(invalid(format!("{name} must be true or false."))),
    }
}

fn parse_port(value: Option<String>, name: &str, default: u16, minimum: u16) -> io::Result<u16> {
    let Some(value) = value else {
        return Ok(default);
    };
    if value.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(port) = value.parse::<u16>()
        && port >= minimum
    {
        return Ok(port);
    }
    Err(invalid(format!(
        "{name} must be a decimal TCP port from {minimum} to 65535."
    )))
}

fn setup_code(
    read: &mut impl FnMut(&str) -> Option<OsString>,
    allow_generated: bool,
) -> io::Result<Option<Zeroizing<String>>> {
    use std::io::Read;
    match (read(HAP_CODE_FILE), read(HAP_CODE)) {
        (Some(_), Some(_)) => Err(invalid(format!(
            "Set only one of {HAP_CODE} and {HAP_CODE_FILE}."
        ))),
        (Some(path), None) => {
            let mut code = Zeroizing::new(String::new());
            std::fs::File::open(path)
                .and_then(|file| file.take(33).read_to_string(&mut code))
                .map_err(|error| io::Error::new(error.kind(), format!("Cannot read {HAP_CODE_FILE}: {error}. Check the path, permissions, and UTF-8 encoding.")))?;
            if code.len() > 32 {
                return Err(invalid(format!(
                    "{HAP_CODE_FILE} must contain only an eight-digit HomeKit setup code (optionally formatted XXX-XX-XXX)."
                )));
            }
            let end = code.trim_end_matches(['\r', '\n']).len();
            code.truncate(end);
            Ok(Some(code))
        }
        (None, Some(code)) => Ok(text(Some(code), HAP_CODE)?.map(Zeroizing::new)),
        (None, None) if allow_generated => Ok(None),
        (None, None) => Err(invalid(format!(
            "{HAP_CONFIG} requires {HAP_CODE} or {HAP_CODE_FILE}."
        ))),
    }
}

fn read_hap_settings(path: PathBuf) -> io::Result<hap::Settings> {
    use std::io::Read;
    const MAX_BYTES: u64 = 16 * 1024;
    let read_error = |error: io::Error| {
        io::Error::new(
            error.kind(),
            format!("Cannot read {HAP_CONFIG}: {error}. Check the file path and permissions."),
        )
    };
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(read_error)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(invalid(format!(
            "{HAP_CONFIG} exceeds the 16 KiB size limit."
        )));
    }
    serde_json::from_slice(&bytes).map_err(|error| invalid(format!("Invalid {HAP_CONFIG} settings at line {}, column {}. Check the JSON syntax, field names and value types.", error.line(), error.column())))
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(values: &[(&str, &str)]) -> io::Result<Settings> {
        Settings::load(|name| {
            values
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).into())
        })
    }

    #[test]
    fn parses_default_and_custom_environment_settings() {
        let defaults = load(&[]).unwrap();
        assert_eq!(
            defaults.management_address,
            "127.0.0.1:8080".parse().unwrap()
        );
        assert!(defaults.admin.is_none());
        assert!(defaults.hap.is_none());
        let (hap, code) = load(&[(HAP_ADDRESS, "192.168.1.50")]).unwrap().hap.unwrap();
        assert!(hap.advertise && hap.live && !hap.second_switch && code.is_none());
        assert_eq!(hap.port, 51826);
        let settings = load(&[
            (MANAGEMENT_PORT, "8081"),
            (HAP_ADDRESS, "127.0.0.1"),
            (HAP_PORT, "51900"),
            (HAP_ADVERTISE, "false"),
            (HAP_LIVE, "false"),
            (HAP_SECOND_SWITCH, "true"),
            (HAP_SWITCH_NAME, "Lab switch"),
            (HAP_SPEC_URL, "https://example.com/spec"),
            (HAP_CODE, "24681357"),
        ])
        .unwrap();
        let (hap, code) = settings.hap.unwrap();
        assert_eq!(
            (settings.management_address.port(), hap.port),
            (8081, 51900)
        );
        assert_eq!(hap.address, Ipv4Addr::LOCALHOST);
        assert!(!hap.advertise && !hap.live && hap.second_switch);
        assert_eq!(hap.switch_name, "Lab switch");
        assert_eq!(hap.spec_url.unwrap().as_str(), "https://example.com/spec");
        assert!(code.unwrap().as_str() == "24681357");
    }

    #[test]
    fn management_lan_bind_requires_complete_credentials() {
        let address = (MANAGEMENT_IP, "192.168.1.50");
        let user = (ADMIN_USER, "admin");
        let password = (ADMIN_PASSWORD, "fixture:secret");
        let settings = load(&[address, (MANAGEMENT_PORT, "8090"), user, password]).unwrap();
        assert_eq!(
            settings.management_address,
            "192.168.1.50:8090".parse().unwrap()
        );
        assert!(settings.admin.is_some());
        assert!(load(&[user, password]).unwrap().admin.is_some());
        for partial in [vec![address], vec![address, user], vec![password]] {
            let message = load(&partial).err().unwrap().to_string();
            assert!(message.contains(ADMIN_USER) && message.contains(ADMIN_PASSWORD));
            assert!(!message.contains("fixture:secret"));
        }
        for ip in ["0.0.0.0", "1.1.1.1", "::1", "not-an-address"] {
            assert!(load(&[(MANAGEMENT_IP, ip), user, password]).is_err());
        }
        assert!(load(&[address, (ADMIN_USER, "admin:invalid"), password]).is_err());
        assert!(load(&[address, user, (ADMIN_PASSWORD, "")]).is_err());
    }

    #[test]
    fn names_invalid_settings_without_printing_their_values() {
        for (name, value) in [
            (HAP_PORT, "65536"),
            (HAP_PORT, "+42"),
            (HAP_LIVE, "secret-value"),
            (HAP_SPEC_URL, "secret-value"),
            (MANAGEMENT_PORT, "0"),
        ] {
            let error = load(&[(HAP_ADDRESS, "192.168.1.50"), (name, value)])
                .err()
                .unwrap()
                .to_string();
            assert!(error.contains(name) && !error.contains("secret-value"));
        }
        for value in ["", "127.0.0.1", "0.0.0.0", "8.8.8.8", "::1", "bad-value"] {
            assert!(
                load(&[(HAP_ADDRESS, value)])
                    .err()
                    .unwrap()
                    .to_string()
                    .contains(HAP_ADDRESS)
            );
        }
        assert!(
            load(&[(HAP_PORT, "51900")])
                .err()
                .unwrap()
                .to_string()
                .contains(HAP_ADDRESS)
        );
        assert_eq!(
            load(&[(HAP_ADDRESS, "192.168.1.50"), (HAP_PORT, "0")])
                .unwrap()
                .hap
                .unwrap()
                .0
                .port,
            0
        );
    }

    #[test]
    fn keeps_legacy_settings_and_rejects_mixed_sources() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("hap.json");
        let code = temp.path().join("hap-code");
        std::fs::write(&path, "{}").unwrap();
        std::fs::write(&code, "24681357\r\n").unwrap();
        let path = path.to_str().unwrap();
        let code = code.to_str().unwrap();
        let (hap, pin) = load(&[(HAP_CONFIG, path), (HAP_CODE_FILE, code)])
            .unwrap()
            .hap
            .unwrap();
        assert!(pin.unwrap().as_str() == "24681357");
        assert!(!hap.advertise && !hap.live);
        assert!(load(&[(HAP_CONFIG, path)]).is_err());
        assert!(load(&[(HAP_CONFIG, path), (HAP_PORT, "51900")]).is_err());
        assert!(load(&[(HAP_CONFIG, path), (HAP_ADDRESS, "192.168.1.50")]).is_err());
        assert!(
            load(&[
                (HAP_CONFIG, path),
                (HAP_CODE_FILE, code),
                (HAP_CODE, "24681357")
            ])
            .is_err()
        );
    }
}
