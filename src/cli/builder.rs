use clap::{Arg, Command};
use crate::model::api::{ApiSpec, HttpMethod};
use crate::model::param::ParamLocation;

pub fn build_api_command(spec: &ApiSpec) -> Command {
    let mut cmd = Command::new(spec.name.clone())
        .about(format!("{} (v{})", spec.title, spec.version));

    for resource in &spec.resources {
        let mut res_cmd = Command::new(resource.name.clone());
        if let Some(desc) = &resource.description {
            res_cmd = res_cmd.about(desc.clone());
        }

        for endpoint in &resource.endpoints {
            let mut ep_cmd = Command::new(endpoint.name.clone());

            if let Some(summary) = &endpoint.summary {
                ep_cmd = ep_cmd.about(format!("[{}] {}", endpoint.method, summary));
            } else {
                ep_cmd = ep_cmd.about(format!("[{}] {}", endpoint.method, endpoint.path));
            }

            for param in &endpoint.parameters {
                let mut arg = Arg::new(param.cli_name.clone())
                    .long(param.cli_name.clone());

                if let Some(desc) = &param.description {
                    arg = arg.help(desc.clone());
                }

                if param.required || param.location == ParamLocation::Path {
                    arg = arg.required(true);
                }

                ep_cmd = ep_cmd.arg(arg);
            }

            // Add --body arg for endpoints that accept a request body
            if endpoint.request_body.is_some() {
                ep_cmd = ep_cmd.arg(
                    Arg::new("body")
                        .long("body")
                        .help("Request body (JSON string)")
                );
            }

            // Add --raw flag for raw output
            ep_cmd = ep_cmd.arg(
                Arg::new("raw")
                    .long("raw")
                    .help("Output raw response body only")
                    .action(clap::ArgAction::SetTrue)
            );

            // Convenience: for GET with no required params, allow running directly
            if endpoint.method == HttpMethod::Get
                && endpoint.parameters.iter().all(|p| !p.required)
                && endpoint.request_body.is_none()
            {
                ep_cmd = ep_cmd.after_help("This endpoint can be called with no arguments.");
            }

            res_cmd = res_cmd.subcommand(ep_cmd);
        }

        cmd = cmd.subcommand(res_cmd);
    }

    cmd
}
