//! WebView launcher for Android offline bundled games and desktop local loopback preview.

#[cfg(not(target_os = "android"))]
const GAME_URL: &str = "https://www.yikm.net/play?id=4275";

/// Resolves the HTTP Content-Type for bundled offline web assets.
pub fn mime_for_path(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".html") || lower.ends_with(".htm") {
        "text/html; charset=utf-8"
    } else if lower.ends_with(".js") || lower.ends_with(".mjs") {
        "application/javascript; charset=utf-8"
    } else if lower.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".svg") {
        "image/svg+xml; charset=utf-8"
    } else if lower.ends_with(".json") {
        "application/json; charset=utf-8"
    } else {
        "application/octet-stream"
    }
}

/// Validates and maps a request path to a relative file inside `assets/gatefront_web/`.
pub fn sanitize_asset_rel(raw_path: &str) -> Option<&str> {
    let clean = raw_path.split('?').next().unwrap_or(raw_path);
    let trimmed = if clean.is_empty() || clean == "/" {
        "index.html"
    } else {
        clean.strip_prefix('/').unwrap_or(clean)
    };
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('\\')
        || trimmed.contains('\0')
        || trimmed.starts_with('/')
    {
        return None;
    }
    Some(trimmed)
}

#[cfg(target_os = "android")]
fn call_android_static(method: &str) -> Result<(), String> {
    use jni::{
        jni_sig, jni_str,
        objects::{JClass, JObject, JValue},
    };

    let app = bevy::window::ANDROID_APP.get().ok_or("安卓窗口尚未就绪")?;
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let result: jni::errors::Result<()> = vm.attach_current_thread(|env| {
        let activity_raw = app.activity_as_ptr().cast();
        let borrowed = unsafe { env.as_cast_raw::<JObject>(&activity_raw) }?;
        let activity = env.new_local_ref(&*borrowed)?;
        let loader = env
            .call_method(
                &activity,
                jni_str!("getClassLoader"),
                jni_sig!("()Ljava/lang/ClassLoader;"),
                &[],
            )?
            .l()?;
        let name = env.new_string("com.aigames.magnetisland.WebGame")?;
        let class = env
            .call_method(
                &loader,
                jni_str!("loadClass"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
                &[JValue::Object(name.as_ref())],
            )?
            .l()?;
        let class = env.cast_local::<JClass>(class)?;
        if method == "openGatefront" {
            env.call_static_method(
                &class,
                jni_str!("openGatefront"),
                jni_sig!("(Landroid/app/Activity;)V"),
                &[JValue::Object(&activity)],
            )?;
        } else {
            env.call_static_method(
                &class,
                jni_str!("open"),
                jni_sig!("(Landroid/app/Activity;)V"),
                &[JValue::Object(&activity)],
            )?;
        }
        Ok(())
    });
    result.map_err(|error| {
        eprintln!("WebGame.{method} JNI failed: {error}");
        error.to_string()
    })
}

#[cfg(target_os = "android")]
pub fn open() -> Result<(), String> {
    call_android_static("open")
}

#[cfg(target_os = "android")]
pub fn open_gatefront() -> Result<(), String> {
    call_android_static("openGatefront")
}

#[cfg(not(target_os = "android"))]
fn open_url_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut cmd = std::process::Command::new("rundll32.exe");
        cmd.arg("url.dll,FileProtocolHandler");
        cmd
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = std::process::Command::new("xdg-open");
    let status = command
        .arg(url)
        .status()
        .map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("浏览器启动失败：{status}"))
    }
}

#[cfg(not(target_os = "android"))]
pub fn open() -> Result<(), String> {
    open_url_in_browser(GAME_URL)
}

#[cfg(not(target_os = "android"))]
fn ensure_gatefront_server() -> Result<String, String> {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    static SERVER_URL: OnceLock<String> = OnceLock::new();
    if let Some(url) = SERVER_URL.get() {
        return Ok(url.clone());
    }

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/gatefront_web");
    if !root.join("index.html").is_file() {
        return Err(format!("未找到离线资源：{}", root.display()));
    }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("启动本地服务失败：{e}"))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let url = format!("http://{addr}/");

    std::thread::Builder::new()
        .name("gatefront-offline-http".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let mut buf = [0u8; 2048];
                let Ok(n) = stream.read(&mut buf) else { continue };
                if n == 0 {
                    continue;
                }
                let req = String::from_utf8_lossy(&buf[..n]);
                let raw_path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let Some(rel) = sanitize_asset_rel(raw_path) else {
                    let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                };
                let target = root.join(rel);
                match std::fs::read(&target) {
                    Ok(body) => {
                        let header = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
                            mime_for_path(rel),
                            body.len()
                        );
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(&body);
                    }
                    Err(_) => {
                        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    }
                }
            }
        })
        .map_err(|e| format!("启动服务线程失败：{e}"))?;

    let _ = SERVER_URL.set(url.clone());
    Ok(url)
}

#[cfg(not(target_os = "android"))]
pub fn open_gatefront() -> Result<(), String> {
    let url = ensure_gatefront_server()?;
    open_url_in_browser(&url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_types_match_offline_bundle() {
        assert!(mime_for_path("index.html").starts_with("text/html"));
        assert!(mime_for_path("engine.js").starts_with("application/javascript"));
        assert_eq!(mime_for_path("cover_hero.webp"), "image/webp");
        assert_eq!(mime_for_path("icon.png"), "image/png");
    }

    #[test]
    fn sanitize_blocks_traversal_and_maps_root() {
        assert_eq!(sanitize_asset_rel("/"), Some("index.html"));
        assert_eq!(sanitize_asset_rel("/engine.js?v=1"), Some("engine.js"));
        assert_eq!(sanitize_asset_rel("/../Cargo.toml"), None);
        assert_eq!(sanitize_asset_rel("/..\\secret"), None);
        assert_eq!(sanitize_asset_rel("//etc/passwd"), None);
    }
}
