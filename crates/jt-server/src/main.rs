//! `jt-server`: runs the JonasToolbox web server and its administration commands.
//!
//! ```text
//! jt-server                    # serve (default)
//! jt-server create-teacher --username jonas --name "Jonas G."
//! jt-server seed-demo          # demo teacher, class and students (not in production)
//! jt-server backup /backups/jonastoolbox.sqlite   # consistent copy of the database
//! ```

use clap::{Parser, Subcommand};
use jt_db::Db;
use jt_server::{Config, build_router};
use jt_services::{AppState, now_unix};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "jt-server", version, about = "JonasToolbox server")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run the web server (default).
    Serve,
    /// Create a teacher account. Without --password, a password is generated and printed.
    CreateTeacher {
        /// Login name (lowercase letters, digits, dots).
        #[arg(long)]
        username: String,
        /// Display name, e.g. "Jonas G.".
        #[arg(long)]
        name: String,
        /// Password (at least 8 characters). Prefer leaving it out: it would stay in the shell history.
        #[arg(long)]
        password: Option<String>,
    },
    /// Create demo data: teacher `prof`, a class and ten students. Refused in production.
    SeedDemo,
    /// Write a consistent copy of the database to a file (safe while the server runs).
    Backup {
        /// Destination file; replaced if it exists.
        path: std::path::PathBuf,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("configuration error: {e}");
            return ExitCode::FAILURE;
        }
    };
    init_logging(&config);
    match run(cli.command.unwrap_or(Command::Serve), config).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!("{e}");
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run(command: Command, config: Config) -> Result<(), Box<dyn std::error::Error>> {
    ensure_data_dir(&config.database_url)?;
    let db = Db::connect(&config.database_url).await?;
    let state = AppState::new(
        db,
        config.environment,
        config.session_hours * 3600,
        config.secure_cookies(),
    );

    match command {
        Command::Serve => serve(state).await,
        Command::CreateTeacher {
            username,
            name,
            password,
        } => {
            let generated = password.is_none();
            let password =
                password.unwrap_or_else(|| jt_core::password::generate_password(&mut rand_rng()));
            jt_services::auth::create_teacher(&state, &username, &name, &password, now_unix())
                .await?;
            println!("Teacher account created: {username}");
            if generated {
                println!(
                    "Password: {password}\n(Store it in your password manager; it is not shown again.)"
                );
            }
            Ok(())
        }
        Command::Backup { path } => {
            state.db.backup_to(&path).await?;
            println!("Backup written to {}", path.display());
            Ok(())
        }
        Command::SeedDemo => {
            let tools: Vec<_> = jt_app::tools::registry::all_tools()
                .iter()
                .map(|t| t.tool_id())
                .collect();
            let now = time_now();
            let year = jt_core::class::school_year_for(now.0, now.1);
            let demo = jt_services::demo::seed(&state, &tools, &year, now_unix()).await?;
            println!(
                "Demo data created.\n\nTeacher  {}  /  {}\n",
                demo.teacher.username, demo.teacher.password
            );
            for s in demo.students {
                println!(
                    "Student  {:<12} {:<10} /  {}",
                    s.display_name, s.username, s.password
                );
            }
            Ok(())
        }
    }
}

/// Runs the web server until Ctrl-C or SIGTERM (`docker stop`).
async fn serve(state: AppState) -> Result<(), Box<dyn std::error::Error>> {
    let conf = leptos::config::get_configuration(None)?;
    let options = conf.leptos_options;
    let addr = options.site_addr;

    // Remove expired sessions every hour.
    let cleanup_db = state.db.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match jt_db::sessions::delete_expired(&cleanup_db, now_unix()).await {
                Ok(n) if n > 0 => tracing::info!(removed = n, "expired sessions removed"),
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "session cleanup failed"),
            }
        }
    });

    tracing::info!(environment = state.environment.name(), %addr, "JonasToolbox listening");
    let app = build_router(state, options);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
    tracing::info!("shutting down");
}

fn init_logging(config: &Config) {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,sqlx=warn"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    if config.json_logs {
        builder.json().init()
    } else {
        builder.init()
    }
}

/// Creates the folder of a file database (`sqlite://data/dev.sqlite` → `data/`).
fn ensure_data_dir(url: &str) -> std::io::Result<()> {
    let path = url
        .trim_start_matches("sqlite://")
        .trim_start_matches("sqlite:");
    let path = path.split('?').next().unwrap_or(path);
    match std::path::Path::new(path).parent() {
        Some(dir) if !dir.as_os_str().is_empty() && !path.contains(":memory:") => {
            std::fs::create_dir_all(dir)
        }
        _ => Ok(()),
    }
}

fn rand_rng() -> impl rand::Rng {
    rand::thread_rng()
}

/// Current (year, month) in UTC.
fn time_now() -> (i32, u8) {
    let now = time::OffsetDateTime::now_utc();
    (now.year(), u8::from(now.month()))
}
