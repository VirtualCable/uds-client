// BSD 3-Clause License
// Copyright (c) 2026, Virtual Cable S.L.
// All rights reserved.
// Authors: Adolfo Gómez, dkmaster at dkmon dot com

use anyhow::Result;
use boa_engine::{
    Context, JsResult, JsValue,
    error::{JsError, JsNativeError},
    js_string,
    object::ObjectInitializer,
    property::Attribute,
    value::TryFromJs,
};

use connection::{tasks, types::TunnelConnectInfo};
use shared::log;

fn add_early_unlinkable_file_fn(
    _: &JsValue,
    args: &[JsValue],
    ctx: &mut Context,
) -> JsResult<JsValue> {
    let file_path = extract_js_args!(args, ctx, String);

    tasks::add_early_unlinkable_file(file_path);

    Ok(JsValue::undefined())
}

fn add_late_unlinkable_file_fn(
    _: &JsValue,
    args: &[JsValue],
    ctx: &mut Context,
) -> JsResult<JsValue> {
    let file_path = extract_js_args!(args, ctx, String);

    tasks::add_late_unlinkable_file(file_path);

    Ok(JsValue::undefined())
}

fn add_waitable_app_fn(_: &JsValue, args: &[JsValue], ctx: &mut Context) -> JsResult<JsValue> {
    let task_handle = extract_js_args!(args, ctx, u32);

    tasks::add_waitable_app(task_handle);

    Ok(JsValue::undefined())
}

// Struct for tunnel start parameters
#[derive(TryFromJs, Default)]
struct TunnelParams {
    addr: String,
    port: u16,
    ticket: String,
    startup_time_ms: Option<u64>,
    check_certificate: Option<bool>,
    local_port: Option<u16>,
    keep_listening_after_timeout: Option<bool>,
    enable_ipv6: Option<bool>,
    shared_secret: Option<Vec<u8>>,
    use_udp: Option<bool>,
    udp_port: Option<u16>,
}

impl TunnelParams {
    fn local_udp_port(&self, tcp_listener_port: u16) -> u16 {
        self.udp_port.unwrap_or(tcp_listener_port)
    }

    fn to_connect_info(&self) -> anyhow::Result<TunnelConnectInfo> {
        Ok(TunnelConnectInfo {
            addr: self.addr.clone(),
            port: self.port,
            ticket: self
                .ticket
                .as_bytes()
                .try_into()
                .map_err(|_| anyhow::anyhow!("Invalid ticket length, must be 32 bytes"))?,
            local_port: self.local_port,
            startup_time_ms: self.startup_time_ms.unwrap_or(0),
            keep_listening_after_timeout: self.keep_listening_after_timeout.unwrap_or(false),
            enable_ipv6: self.enable_ipv6.unwrap_or(false),
            use_udp: self.use_udp.unwrap_or(false),
            udp_port: self.udp_port,
            shared_secret: self
                .shared_secret
                .as_ref()
                .map(|s| {
                    s.as_slice()
                        .try_into()
                        .map_err(|_| anyhow::anyhow!("Invalid shared secret length"))
                })
                .transpose()?,
        })
    }
}

async fn start_tunel_fn(
    _: &JsValue,
    args: &[JsValue],
    ctx: &std::cell::RefCell<&mut Context>,
) -> JsResult<JsValue> {
    let params = {
        let mut ctx_borrow = ctx.borrow_mut();
        extract_js_args!(args, &mut *ctx_borrow, TunnelParams)
    };
    log::debug!(
        "Starting tunnel to {}:{} with ticket {}, check_certificate: {:?} (ignored: TLS verification is a build-time setting), listen_timeout_ms: {:?}, local_port: {:?}, keep_listening_after_timeout: {:?}, enable_ipv6: {:?}, shared_secret: {:?}, use_udp: {:?}, udp_port: {:?}",
        params.addr,
        params.port,
        params.ticket,
        params.check_certificate,
        params.startup_time_ms,
        params.local_port,
        params.keep_listening_after_timeout,
        params.enable_ipv6,
        params.shared_secret,
        params.use_udp,
        params.udp_port,
    );
    let tunnel_info = params
        .to_connect_info()
        .map_err(|e| JsError::from_native(JsNativeError::error().with_message(e.to_string())))?;

    let port = connection::start_tunnel(tunnel_info)
        .await
        .map_err(|e| JsError::from_native(JsNativeError::error().with_message(format!("{}", e))))?;

    let udp_port = params.local_udp_port(port);

    // Re-borrow the context to create the result object
    let result = {
        let mut ctx_borrow = ctx.borrow_mut();
        ObjectInitializer::new(*ctx_borrow)
            .property(js_string!("port"), port, Attribute::READONLY)
            .property(js_string!("udp_port"), udp_port, Attribute::READONLY)
            .build()
    };

    // Note: comments for future reference, not a real case
    // let error_function = FunctionObjectBuilder::new(
    //         ctx.realm(),
    //         NativeFunction::from_fn_ptr(error_fn)
    //     )
    //     .name(js_string!("error"))
    //     .length(1)
    //     .build();

    Ok(JsValue::from(result))
}

pub(super) fn register(ctx: &mut Context) -> Result<()> {
    register_js_module!(
        ctx,
        "Tasks",
        // Sync functions
        [
            ("addEarlyUnlinkableFile", add_early_unlinkable_file_fn, 1),
            ("addLateUnlinkableFile", add_late_unlinkable_file_fn, 1),
            ("addWaitableApp", add_waitable_app_fn, 1),
        ],
        // Async functions
        [("startTunnel", start_tunel_fn, 8),],
    );
    Ok(())
}

#[macro_export]
macro_rules! tr {
    // Simple translation
    ($msg:expr) => {
        $crate::intl::CATALOG.gettext($msg)
    };

    // Translation with parameters
    ($msg:expr, $($arg:expr),+ $(,)?) => {{
        let raw = $crate::intl::CATALOG.gettext($msg);
        $crate::intl::macros::interpolate(&raw, &[ $( &$arg ),+ ])
    }};

    // Plural translation
    ($sing:expr, $plur:expr, $n:expr) => {{
        let raw = $crate::intl::CATALOG.ngettext($sing, $plur, $n);
        $crate::intl::macros::interpolate(&raw, &[ &$n ])
    }};
}

#[cfg(test)]
mod tests {
    use crate::log;
    use crate::{create_context, exec_script};

    use super::*;

    use anyhow::Result;

    #[tokio::test]
    async fn test_add_early_unlinkable_file() -> Result<()> {
        log::setup_logging("debug", log::LogType::Test);
        let mut ctx = create_context(None)?;
        register(&mut ctx)?;

        let script = r#"
            Tasks.addEarlyUnlinkableFile("file_to_delete_early.txt");
        "#;
        _ = exec_script(&mut ctx, script).await;
        Ok(())
    }

    #[tokio::test]
    async fn test_add_late_unlinkable_file() -> Result<()> {
        log::setup_logging("debug", log::LogType::Test);
        let mut ctx = create_context(None)?;
        register(&mut ctx)?;

        let script = r#"
            Tasks.addLateUnlinkableFile("file_to_delete_late.txt");
        "#;
        _ = exec_script(&mut ctx, script).await;
        Ok(())
    }

    #[tokio::test]
    async fn test_add_waitable_app() -> Result<()> {
        log::setup_logging("debug", log::LogType::Test);
        let mut ctx = create_context(None)?;
        register(&mut ctx)?;
        let script = r#"
            Tasks.addWaitableApp(12345);
        "#;
        _ = exec_script(&mut ctx, script).await;
        Ok(())
    }

    // ── Unit tests (no JS context needed) ──────────────────

    #[test]
    fn tunnel_params_valid_ticket() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            ..Default::default()
        };
        assert!(p.to_connect_info().is_ok());
    }

    #[test]
    fn tunnel_params_invalid_ticket_length() {
        let p = TunnelParams {
            ticket: "short".into(),
            ..Default::default()
        };
        assert!(p.to_connect_info().is_err());
    }

    #[test]
    fn tunnel_params_defaults() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            ..Default::default()
        };
        let info = p.to_connect_info().unwrap();
        assert_eq!(info.startup_time_ms, 0);
        assert!(!info.keep_listening_after_timeout);
        assert!(!info.enable_ipv6);
        assert!(info.shared_secret.is_none());
        assert!(!info.use_udp);
        assert!(info.udp_port.is_none());
    }

    #[test]
    fn tunnel_params_udp_explicit() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            use_udp: Some(true),
            udp_port: Some(13389),
            ..Default::default()
        };
        let info = p.to_connect_info().unwrap();
        assert!(info.use_udp);
        assert_eq!(info.udp_port, Some(13389));
    }

    #[test]
    fn tunnel_params_local_udp_port_defaults_to_the_tcp_listener() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            use_udp: Some(true),
            ..Default::default()
        };
        assert_eq!(p.local_udp_port(50123), 50123);
    }

    #[test]
    fn tunnel_params_local_udp_port_keeps_an_explicit_override() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            use_udp: Some(true),
            udp_port: Some(13389),
            ..Default::default()
        };
        assert_eq!(p.local_udp_port(50123), 13389);
    }

    #[test]
    fn tunnel_params_explicit_values() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            startup_time_ms: Some(5000),
            keep_listening_after_timeout: Some(true),
            enable_ipv6: Some(true),
            check_certificate: Some(false),
            ..Default::default()
        };
        let info = p.to_connect_info().unwrap();
        assert_eq!(info.startup_time_ms, 5000);
        assert!(info.keep_listening_after_timeout);
        assert!(info.enable_ipv6);
    }

    #[test]
    fn tunnel_params_check_certificate_is_accepted_but_ignored() {
        // Scripts may still pass `check_certificate`, it must parse fine but
        // never reach the tunnel info: TLS verification is a build-time
        // setting (`shared::tls::insecure_tls_bypass_allowed`).
        let p = TunnelParams {
            ticket: "A".repeat(48),
            check_certificate: Some(false),
            ..Default::default()
        };
        assert!(p.to_connect_info().is_ok());
    }

    #[test]
    fn tunnel_params_shared_secret_valid() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            shared_secret: Some(vec![0u8; 32]),
            ..Default::default()
        };
        let info = p.to_connect_info().unwrap();
        assert!(info.shared_secret.is_some());
    }

    #[test]
    fn tunnel_params_shared_secret_invalid_length() {
        let p = TunnelParams {
            ticket: "A".repeat(48),
            shared_secret: Some(vec![0u8; 31]),
            ..Default::default()
        };
        assert!(p.to_connect_info().is_err());
    }
}
