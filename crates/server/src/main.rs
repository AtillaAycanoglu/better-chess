use better_chess_server::db::Db;
use better_chess_server::payments::Payments;
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, future};
use tokio::net::TcpListener;

const HELP: &str = "\
The game server of Better Chess.

Usage: better-chess-server [options]

  --listen ADDRESS   Where to wait for players. Default: 127.0.0.1:7878, which
                     only this computer can reach. Also: BC_LISTEN
  --database FILE    Where accounts are kept. Default: better-chess.db in the
                     current folder. Also: BC_DATABASE
  --behind-proxy     Take players' addresses from X-Forwarded-For. Only for a
                     server that nobody can reach except through the proxy
  --test-payments    Give packs of Crowns away for free, to try the store
  --help             Show this
";

struct Options {
    listen: String,
    database: PathBuf,
    behind_proxy: bool,
    payments: Payments,
}

impl Options {
    /// `None` if only the help was asked for.
    fn read(mut args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
        let mut options = Options {
            listen: env::var("BC_LISTEN")
                .unwrap_or_else(|_| format!("127.0.0.1:{}", protocol::DEFAULT_PORT)),
            database: env::var_os("BC_DATABASE")
                .map_or_else(|| "better-chess.db".into(), PathBuf::from),
            behind_proxy: false,
            payments: Payments::Closed,
        };
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--listen" => options.listen = value()?,
                "--database" => options.database = value()?.into(),
                "--behind-proxy" => options.behind_proxy = true,
                "--test-payments" => options.payments = Payments::Test,
                "--help" | "-h" => return Ok(None),
                _ => return Err(format!("unknown option {arg}, see --help")),
            }
        }
        Ok(Some(options))
    }
}

fn main() -> ExitCode {
    let options = match Options::read(env::args().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::from(2);
        }
    };
    match serve(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[tokio::main]
async fn serve(options: Options) -> Result<(), Box<dyn Error>> {
    let Options { listen, database, behind_proxy, payments } = options;
    let db = Db::open(&database).map_err(|e| format!("{}: {e}", database.display()))?;
    let listener = TcpListener::bind(&listen).await.map_err(|e| format!("{listen}: {e}"))?;
    if payments == Payments::Test {
        eprintln!("************************************************************");
        eprintln!("* WARNING: --test-payments gives everyone Crowns for free. *");
        eprintln!("* Never use it on a public server.                         *");
        eprintln!("************************************************************");
    }
    println!("listening on ws://{}, accounts in {}", listener.local_addr()?, database.display());
    better_chess_server::run(listener, db, payments, behind_proxy, asked_to_stop()).await
}

/// Done on Ctrl-C, and on Unix when a service manager ends the server.
async fn asked_to_stop() {
    #[cfg(unix)]
    let terminated = async {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut signal) => drop(signal.recv().await),
            Err(_) => future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminated = future::pending::<()>();
    tokio::select! {
        Ok(()) = tokio::signal::ctrl_c() => {}
        () = terminated => {}
    }
}
