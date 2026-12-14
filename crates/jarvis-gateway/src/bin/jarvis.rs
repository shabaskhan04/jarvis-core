#[tokio::main(flavor = "current_thread")]
async fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["nodes", "remove"] {
        return if jarvis_services::cluster::remove().is_ok() {
            std::process::ExitCode::SUCCESS
        } else {
            std::process::ExitCode::FAILURE
        };
    }
    if let Err(code) =
        jarvis_gateway::run(&args.iter().map(String::as_str).collect::<Vec<_>>()).await
    {
        eprintln!("jarvis: {code}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
