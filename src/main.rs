mod cli;
mod error;
mod http;
mod model;
mod output;
mod spec;
mod store;

use clap::{Arg, Command};
use std::process;

#[tokio::main]
async fn main() {
    let exit_code = run().await;
    process::exit(exit_code);
}

async fn run() -> i32 {
    // Build top-level command with static subcommands
    let mut app = Command::new("apigen")
        .version("0.1.0")
        .about("Auto-generate agent-ready CLIs from API docs")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("add")
                .about("Register an API from an OpenAPI spec file")
                .arg(Arg::new("spec").required(true).help("Path to OpenAPI spec file"))
                .arg(
                    Arg::new("name")
                        .long("name")
                        .short('n')
                        .help("Override the API name (default: derived from spec title)"),
                )
                .arg(
                    Arg::new("base-url")
                        .long("base-url")
                        .help("Override the base URL from the spec"),
                ),
        )
        .subcommand(Command::new("list").about("List registered APIs"))
        .subcommand(
            Command::new("remove")
                .about("Remove a registered API")
                .arg(Arg::new("api").required(true).help("API name to remove")),
        )
        .subcommand(
            Command::new("auth")
                .about("Manage API authentication")
                .arg(Arg::new("api").required(true).help("API name"))
                .arg(
                    Arg::new("set")
                        .long("set")
                        .num_args(2)
                        .value_names(["SCHEME", "VALUE"])
                        .help("Set credential: --set <scheme_name> <value>"),
                )
                .arg(
                    Arg::new("show")
                        .long("show")
                        .action(clap::ArgAction::SetTrue)
                        .help("Show stored credentials"),
                ),
        );

    // Dynamically add registered API subcommands
    let registered = store::registry::list_specs().unwrap_or_default();
    for api_name in &registered {
        if let Ok(spec) = store::registry::load_spec(api_name) {
            let api_cmd = cli::builder::build_api_command(&spec);
            app = app.subcommand(api_cmd);
        }
    }

    let matches = app.get_matches();

    match matches.subcommand() {
        Some(("add", sub)) => cmd_add(sub).await,
        Some(("list", _)) => cmd_list(),
        Some(("remove", sub)) => cmd_remove(sub),
        Some(("auth", sub)) => cmd_auth(sub),
        Some((api_name, sub)) => cmd_api_call(api_name, sub).await,
        None => 3,
    }
}

async fn cmd_add(matches: &clap::ArgMatches) -> i32 {
    let spec_path = matches.get_one::<String>("spec").unwrap();

    let content = match spec::loader::load_spec_from_file(spec_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading spec: {}", e);
            return 3;
        }
    };

    let openapi = match spec::parser::parse_openapi(&content) {
        Ok(api) => api,
        Err(e) => {
            eprintln!("Error parsing spec: {}", e);
            return 3;
        }
    };

    let name_override = matches.get_one::<String>("name");
    let default_name = to_slug(&openapi.info.title);
    let name = name_override.map(|s| s.as_str()).unwrap_or(&default_name);

    let mut api_spec = match spec::normalizer::normalize(&openapi, name) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error normalizing spec: {}", e);
            return 3;
        }
    };

    if let Some(base_url) = matches.get_one::<String>("base-url") {
        api_spec.base_url = base_url.clone();
    }

    let resource_count: usize = api_spec.resources.len();
    let endpoint_count: usize = api_spec.resources.iter().map(|r| r.endpoints.len()).sum();

    if let Err(e) = store::registry::save_spec(&api_spec) {
        eprintln!("Error saving spec: {}", e);
        return 3;
    }

    println!(
        "Registered API '{}' ({} resources, {} endpoints)",
        name, resource_count, endpoint_count
    );
    0
}

fn cmd_list() -> i32 {
    match store::registry::list_specs() {
        Ok(names) => {
            if names.is_empty() {
                println!("No APIs registered. Use 'apigen add <spec-file>' to register one.");
            } else {
                println!("Registered APIs:");
                for name in &names {
                    if let Ok(spec) = store::registry::load_spec(name) {
                        println!("  {} - {} (v{})", name, spec.title, spec.version);
                    } else {
                        println!("  {}", name);
                    }
                }
            }
            0
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            3
        }
    }
}

fn cmd_remove(matches: &clap::ArgMatches) -> i32 {
    let api = matches.get_one::<String>("api").unwrap();
    match store::registry::remove_spec(api) {
        Ok(()) => {
            println!("Removed API '{}'", api);
            0
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            3
        }
    }
}

fn cmd_auth(matches: &clap::ArgMatches) -> i32 {
    let api = matches.get_one::<String>("api").unwrap();

    if let Some(values) = matches.get_many::<String>("set") {
        let values: Vec<&String> = values.collect();
        if values.len() == 2 {
            let scheme = values[0];
            let value = values[1];
            match store::credentials::set_credential(api, scheme, value) {
                Ok(()) => {
                    println!("Credential '{}' set for API '{}'", scheme, api);
                    return 0;
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    return 3;
                }
            }
        }
    }

    if matches.get_flag("show") {
        match store::credentials::get_credentials(api) {
            Ok(creds) => {
                if creds.is_empty() {
                    println!("No credentials stored for '{}'", api);
                } else {
                    println!("Credentials for '{}':", api);
                    for c in &creds {
                        let masked = if c.value.len() > 4 {
                            format!("{}...", &c.value[..4])
                        } else {
                            "****".to_string()
                        };
                        println!("  {} = {}", c.scheme_name, masked);
                    }
                }
                return 0;
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                return 3;
            }
        }
    }

    eprintln!("Use --set <scheme> <value> or --show");
    3
}

async fn cmd_api_call(api_name: &str, matches: &clap::ArgMatches) -> i32 {
    let spec = match store::registry::load_spec(api_name) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: {}", e);
            return 3;
        }
    };

    let (resource_name, resource_matches) = match matches.subcommand() {
        Some((name, sub)) => (name, sub),
        None => {
            eprintln!("No resource specified. Use --help to see available resources.");
            return 3;
        }
    };

    let (endpoint_name, endpoint_matches) = match resource_matches.subcommand() {
        Some((name, sub)) => (name, sub),
        None => {
            eprintln!("No endpoint specified. Use --help to see available endpoints.");
            return 3;
        }
    };

    let mut resolved = match cli::dispatcher::resolve(&spec, resource_name, endpoint_name, endpoint_matches) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: {}", e);
            return 3;
        }
    };

    // Inject auth credentials
    let credentials = store::credentials::get_credentials(api_name).unwrap_or_default();
    http::auth_injector::inject_auth(&mut resolved, &spec.security_schemes, &credentials);

    let raw = resolved.raw_output;

    match http::client::execute(&resolved).await {
        Ok(response) => {
            let status = response.status().as_u16();
            let output = output::formatter::format_response(response, raw).await;
            println!("{}", output);

            match status {
                200..=299 => 0,
                400..=499 => 1,
                500..=599 => 2,
                _ => 0,
            }
        }
        Err(e) => {
            eprintln!("HTTP error: {}", e);
            3
        }
    }
}

fn to_slug(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
