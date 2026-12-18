//! Zed extension for XSLT 1.0–3.0. The work is done by xslt-tools
//! (<https://github.com/hutchkintoot/xslt-tools>, Saxon-HE): `java -jar xslt-tools.jar lsp`
//! is the language server and `... dap` the debug adapter. The jar is downloaded from the
//! latest xslt-tools release unless `lsp.xslt-ls.settings.jar` points at one.

use std::fs;

use zed_extension_api::{
    self as zed, DebugAdapterBinary, DebugConfig, DebugRequest, DebugScenario, DebugTaskDefinition,
    DownloadedFileType, GithubReleaseOptions, LanguageServerId, LanguageServerInstallationStatus,
    StartDebuggingRequestArguments, StartDebuggingRequestArgumentsRequest, TaskTemplate, Worktree,
    serde_json, settings::LspSettings,
};

const SERVER_ID: &str = "xslt-ls";
const ADAPTER: &str = "XSLT";
const SERVER_REPO: &str = "hutchkintoot/xslt-tools";
/// Downloaded jars are stored as `xslt-tools-VERSION.jar` in the extension's working folder.
const JAR_PREFIX: &str = "xslt-tools-";

#[derive(Default)]
struct XsltExtension {
    /// The downloaded jar, once found or fetched in this session.
    cached_jar: Option<String>,
}

/// The command line that starts the jar: java, its options, and the jar.
struct Launch {
    java: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

impl XsltExtension {
    /// Reads `lsp.xslt-ls.settings` (`java`, `jar`, `jvm_args`); both the language server
    /// and the debug adapter use them.
    fn launch(
        &mut self,
        worktree: &Worktree,
        id: Option<&LanguageServerId>,
    ) -> Result<Launch, String> {
        let settings = LspSettings::for_worktree(SERVER_ID, worktree).ok();
        let custom = settings.as_ref().and_then(|s| s.settings.clone());
        let get = |key: &str| -> Option<String> {
            custom
                .as_ref()
                .and_then(|v| v.get(key))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        let env: Vec<(String, String)> = worktree.shell_env();
        let home = env
            .iter()
            .find(|(k, _)| k == "HOME")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let expand = |p: String| -> String {
            if let Some(rest) = p.strip_prefix("~/") {
                format!("{home}/{rest}")
            } else {
                p
            }
        };

        let java = settings
            .as_ref()
            .and_then(|s| s.binary.as_ref())
            .and_then(|b| b.path.clone())
            .or_else(|| get("java"))
            .map(expand)
            .or_else(|| {
                env.iter()
                    .find(|(k, _)| k == "JAVA_HOME")
                    .map(|(_, v)| format!("{v}/bin/java"))
            })
            .or_else(|| worktree.which("java"))
            .ok_or_else(|| {
                "Java 21 or newer was not found. Install it, or set lsp.xslt-ls.settings.java to the java binary."
                    .to_string()
            })?;
        let jar = match get("jar") {
            Some(j) => expand(j),
            None => self.server_jar(id)?,
        };

        let mut args: Vec<String> = custom
            .as_ref()
            .and_then(|v| v.get("jvm_args"))
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_else(|| vec!["-Xss8m".into(), "-XX:+UseSerialGC".into()]);
        args.push("-jar".into());
        args.push(jar);
        Ok(Launch { java, args, env })
    }

    /// The jar from the latest xslt-tools release, downloaded once per version. Offline, the
    /// newest jar downloaded earlier is used.
    fn server_jar(&mut self, id: Option<&LanguageServerId>) -> Result<String, String> {
        if let Some(jar) = &self.cached_jar
            && fs::metadata(jar).is_ok_and(|m| m.is_file())
        {
            return Ok(jar.clone());
        }
        let status = |s: LanguageServerInstallationStatus| {
            if let Some(id) = id {
                zed::set_language_server_installation_status(id, &s);
            }
        };
        status(LanguageServerInstallationStatus::CheckingForUpdate);
        let jar = match Self::download_latest(&status) {
            Ok(jar) => jar,
            Err(e) => match Self::downloaded_jars().pop() {
                Some(jar) => jar,
                None => {
                    let msg = format!(
                        "could not download xslt-tools from github.com/{SERVER_REPO}: {e}. \
                         Set lsp.xslt-ls.settings.jar to a local xslt-tools jar instead."
                    );
                    status(LanguageServerInstallationStatus::Failed(msg.clone()));
                    return Err(msg);
                }
            },
        };
        status(LanguageServerInstallationStatus::None);
        // An absolute path: java runs in the project folder, not in the extension's.
        let abs = std::env::current_dir()
            .map_err(|e| format!("extension folder: {e}"))?
            .join(&jar)
            .to_string_lossy()
            .into_owned();
        self.cached_jar = Some(abs.clone());
        Ok(abs)
    }

    fn download_latest(
        status: &dyn Fn(LanguageServerInstallationStatus),
    ) -> Result<String, String> {
        let release = zed::latest_github_release(
            SERVER_REPO,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let version = release.version.trim_start_matches('v');
        let asset_name = format!("xslt-tools-{version}-all.jar");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("release {} has no {asset_name}", release.version))?;
        let jar = format!("{JAR_PREFIX}{version}.jar");
        if !fs::metadata(&jar).is_ok_and(|m| m.is_file()) {
            status(LanguageServerInstallationStatus::Downloading);
            zed::download_file(&asset.download_url, &jar, DownloadedFileType::Uncompressed)
                .map_err(|e| format!("downloading {asset_name}: {e}"))?;
            for old in Self::downloaded_jars() {
                if old != jar {
                    fs::remove_file(&old).ok();
                }
            }
        }
        Ok(jar)
    }

    /// Jars downloaded earlier, oldest version first.
    fn downloaded_jars() -> Vec<String> {
        let mut jars: Vec<(Vec<u64>, String)> = fs::read_dir(".")
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|name| {
                let version = name.strip_prefix(JAR_PREFIX)?.strip_suffix(".jar")?;
                let key = version
                    .split(['.', '-'])
                    .map(|p| p.parse().unwrap_or(0))
                    .collect();
                Some((key, name))
            })
            .collect();
        jars.sort();
        jars.into_iter().map(|(_, name)| name).collect()
    }
}

impl zed::Extension for XsltExtension {
    fn new() -> Self {
        XsltExtension::default()
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command, String> {
        let mut l = self.launch(worktree, Some(id))?;
        l.args.push("lsp".into());
        Ok(zed::Command {
            command: l.java,
            args: l.args,
            env: l.env,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>, String> {
        Ok(LspSettings::for_worktree(SERVER_ID, worktree)
            .ok()
            .and_then(|s| s.initialization_options))
    }

    fn get_dap_binary(
        &mut self,
        adapter_name: String,
        config: DebugTaskDefinition,
        _user_provided_debug_adapter_path: Option<String>,
        worktree: &Worktree,
    ) -> Result<DebugAdapterBinary, String> {
        if adapter_name != ADAPTER {
            return Err(format!("unknown debug adapter {adapter_name}"));
        }
        let mut cfg: serde_json::Value = serde_json::from_str(&config.config)
            .map_err(|e| format!("invalid debug configuration: {e}"))?;
        let root = worktree.root_path();
        if let Some(obj) = cfg.as_object_mut() {
            obj.entry("cwd")
                .or_insert_with(|| serde_json::Value::String(root.clone()));
        }
        let mut l = self.launch(worktree, None)?;
        l.args.push("dap".into());
        Ok(DebugAdapterBinary {
            command: Some(l.java),
            arguments: l.args,
            envs: l.env,
            cwd: Some(root),
            connection: None,
            request_args: StartDebuggingRequestArguments {
                configuration: cfg.to_string(),
                request: StartDebuggingRequestArgumentsRequest::Launch,
            },
        })
    }

    fn dap_request_kind(
        &mut self,
        adapter_name: String,
        config: serde_json::Value,
    ) -> Result<StartDebuggingRequestArgumentsRequest, String> {
        if adapter_name != ADAPTER {
            return Err(format!("unknown debug adapter {adapter_name}"));
        }
        match config.get("request").and_then(|r| r.as_str()) {
            Some("launch") | None => Ok(StartDebuggingRequestArgumentsRequest::Launch),
            Some(other) => Err(format!(
                "the XSLT debugger cannot '{other}'; use \"request\": \"launch\""
            )),
        }
    }

    /// From the "new session" dialog: the program is the stylesheet or XML file to run.
    fn dap_config_to_scenario(&mut self, config: DebugConfig) -> Result<DebugScenario, String> {
        let DebugRequest::Launch(launch) = config.request else {
            return Err("the XSLT debugger can only launch transformations".into());
        };
        let mut cfg = serde_json::json!({
            "request": "launch",
            "file": launch.program,
        });
        if let Some(cwd) = launch.cwd {
            cfg["cwd"] = serde_json::Value::String(cwd);
        }
        if config.stop_on_entry == Some(true) {
            cfg["stopOnEntry"] = serde_json::Value::Bool(true);
        }
        Ok(DebugScenario {
            label: config.label,
            adapter: ADAPTER.into(),
            build: None,
            config: cfg.to_string(),
            tcp_connection: None,
        })
    }

    /// Lets the "XSLT: run" tasks be debugged too: `xslt run FILE [--scenario NAME]`.
    fn dap_locator_create_scenario(
        &mut self,
        _locator_name: String,
        build_task: TaskTemplate,
        resolved_label: String,
        _debug_adapter_name: String,
    ) -> Option<DebugScenario> {
        let is_xslt = build_task.command == "xslt" || build_task.command.ends_with("/xslt");
        if !is_xslt || build_task.args.first().map(String::as_str) != Some("run") {
            return None;
        }
        let file = build_task
            .args
            .iter()
            .skip(1)
            .find(|a| !a.starts_with("--"))?
            .clone();
        let mut cfg = serde_json::json!({ "request": "launch", "file": file });
        if let Some(i) = build_task
            .args
            .iter()
            .position(|a| a == "--scenario" || a == "-s")
            && let Some(name) = build_task.args.get(i + 1)
        {
            cfg["scenario"] = serde_json::Value::String(name.clone());
        }
        if let Some(cwd) = build_task.cwd {
            cfg["cwd"] = serde_json::Value::String(cwd);
        }
        Some(DebugScenario {
            label: resolved_label.replacen("run", "debug", 1),
            adapter: ADAPTER.into(),
            build: None,
            config: cfg.to_string(),
            tcp_connection: None,
        })
    }
}

zed::register_extension!(XsltExtension);
