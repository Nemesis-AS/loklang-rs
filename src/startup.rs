use std::{
    collections::HashMap,
    env, fs, io,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
};

use actix_web::http::Uri;

pub struct StartupConfig {
    pub trusted_proxy: Option<IpAddr>,
    pub address: SocketAddr,
    pub origin: String,
    pub browse_roots: Vec<PathBuf>,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn read_ini() -> io::Result<HashMap<String, String>> {
    let path = env::current_exe()?.with_file_name("config.ini");
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(error) => return Err(io::Error::other(format!("{}: {error}", path.display()))),
    };
    let mut values = HashMap::new();
    let mut in_config = false;
    for (index, line) in source.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_config = line == "[config]";
            continue;
        }
        if in_config {
            let (key, value) = line.split_once('=').ok_or_else(|| {
                invalid(format!(
                    "{}:{}: expected key = value",
                    path.display(),
                    index + 1
                ))
            })?;
            values.insert(key.trim().to_owned(), value.trim().to_owned());
        }
    }
    Ok(values)
}

fn env_value(name: &str) -> io::Result<Option<String>> {
    match env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(invalid(format!("{name}: {error}"))),
    }
}

fn cli_port() -> io::Result<Option<String>> {
    let mut args = env::args().skip(1);
    let mut port = None;
    while let Some(arg) = args.next() {
        let value = if arg == "--port" {
            args.next()
                .ok_or_else(|| invalid("--port requires a number"))?
        } else if let Some(value) = arg.strip_prefix("--port=") {
            value.to_owned()
        } else {
            return Err(invalid(format!(
                "Unknown argument {arg}. Usage: loklang [--port PORT]"
            )));
        };
        if port.replace(value).is_some() {
            return Err(invalid("--port can only be specified once"));
        }
    }
    Ok(port)
}

impl StartupConfig {
    pub fn load() -> io::Result<Self> {
        let mut file = read_ini()?;
        let port = cli_port()?
            .or(env_value("LOKLANG_PORT")?)
            .or_else(|| file.remove("port"))
            .unwrap_or_else(|| "8080".into())
            .parse::<u16>()
            .ok()
            .filter(|port| *port != 0)
            .ok_or_else(|| invalid("Port must be an integer from 1 to 65535"))?;
        let bind = file.remove("bind").unwrap_or_else(|| "127.0.0.1".into());
        let ip: IpAddr = bind
            .parse()
            .map_err(|_| invalid("bind must be an IP address"))?;
        let address = SocketAddr::new(ip, port);
        let origin = env_value("LOKLANG_PUBLIC_ORIGIN")?
            .or_else(|| file.remove("public_origin"))
            .unwrap_or_else(|| format!("http://{address}"));
        let origin = normalize_origin(&origin, ip)?;
        let trusted_proxy = file
            .remove("trusted_proxy")
            .map(|ip| {
                ip.parse::<IpAddr>()
                    .map_err(|_| invalid("trusted_proxy must be an IP address"))
            })
            .transpose()?;
        let browse_roots = file
            .remove("browse_roots")
            .into_iter()
            .flat_map(|value| env::split_paths(&value).collect::<Vec<_>>())
            .filter(|path| !path.as_os_str().is_empty())
            .map(|path| {
                if !path.is_absolute() {
                    return Err(invalid("Each browse_roots entry must be absolute"));
                }
                // A removable library drive may be offline at startup.
                Ok(path)
            })
            .collect::<io::Result<_>>()?;
        Ok(Self {
            trusted_proxy,
            address,
            origin,
            browse_roots,
        })
    }
}

fn normalize_origin(origin: &str, ip: IpAddr) -> io::Result<String> {
    let uri: Uri = origin
        .parse()
        .map_err(|_| invalid("public_origin must be an HTTP(S) origin"))?;
    let authority = uri
        .authority()
        .ok_or_else(|| invalid("public_origin must include a host"))?;
    let scheme = uri
        .scheme_str()
        .ok_or_else(|| invalid("public_origin must include a scheme"))?;
    if origin.trim_end_matches('/') != format!("{scheme}://{authority}")
        || authority.as_str().contains('@')
        || !matches!(scheme, "http" | "https")
    {
        return Err(invalid(
            "public_origin must be an HTTP(S) origin without a path",
        ));
    }
    if scheme == "http"
        && (!ip.is_loopback() || !matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]")))
    {
        return Err(invalid(
            "Network access requires an HTTPS public_origin behind a reverse proxy",
        ));
    }
    Ok(url::Url::parse(origin)
        .map_err(|_| invalid("Invalid public_origin"))?
        .origin()
        .ascii_serialization())
}

#[test]
fn browser_origins() {
    let ip = "127.0.0.1".parse().unwrap();
    for (input, expected) in [
        (
            "https://Music.example.com:443/",
            "https://music.example.com",
        ),
        ("http://localhost:80", "http://localhost"),
        (
            "https://music.example.com:8443",
            "https://music.example.com:8443",
        ),
    ] {
        assert_eq!(normalize_origin(input, ip).unwrap(), expected);
    }
    assert!(normalize_origin("https://example.com/path", ip).is_err());
}
