use std::{
    io,
    net::TcpListener,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use actix_web::{
    dev::Server,
    middleware,
    web::{self, Data},
    App, HttpServer,
};
use tokio::sync::{mpsc, watch};

use crate::{
    auth::Auth,
    db::DbPool,
    library::{self, Command, Library, RestartStatus, Worker},
    routes::{self, AcceptingRequests},
    startup::StartupConfig,
};

struct ServerFactory {
    listener: TcpListener,
    startup: Data<StartupConfig>,
    pool: Data<DbPool>,
    auth: Data<Auth>,
    library: Data<Library>,
}

impl ServerFactory {
    async fn launch(&self) -> io::Result<(Server, Data<AcceptingRequests>)> {
        let pool = self.pool.clone();
        let auth = self.auth.clone();
        let startup = self.startup.clone();
        let library = self.library.clone();
        let accepting_requests = Data::new(AcceptingRequests(AtomicBool::new(false)));
        let gate = accepting_requests.clone();
        let workers = std::thread::available_parallelism().map_or(1, |count| count.get().min(4));
        let (new_worker, mut initialized) = watch::channel(0usize);
        let mut server = HttpServer::new(move || {
            let new_worker = new_worker.clone();
            App::new()
                .app_data(pool.clone())
                .app_data(auth.clone())
                .app_data(startup.clone())
                .app_data(library.clone())
                .app_data(gate.clone())
                .app_data(web::JsonConfig::default().limit(8 * 1024))
                .data_factory(move || {
                    let new_worker = new_worker.clone();
                    async move {
                        new_worker.send_modify(|count| *count += 1);
                        Ok::<(), io::Error>(())
                    }
                })
                .wrap(middleware::from_fn(routes::guard))
                .configure(routes::register)
        })
        .disable_signals()
        .workers(workers)
        .shutdown_timeout(5)
        .listen(self.listener.try_clone()?)?
        .run();

        let ready = tokio::select! {
            result = &mut server => {
                return Err(result.err().unwrap_or_else(|| io::Error::other("HTTP server stopped during startup")));
            }
            result = tokio::time::timeout(
                Duration::from_secs(10),
                initialized.wait_for(|count| *count >= workers),
            ) => matches!(result, Ok(Ok(_))),
        };
        if !ready {
            let _ = stop_server(server, None, false).await;
            return Err(io::Error::other(
                "Timed out starting Loklang's HTTP workers",
            ));
        }
        Ok((server, accepting_requests))
    }

    fn start_library(&self, config: library::LibraryConfig) -> Worker {
        self.library
            .start(config, self.pool.get_ref().clone(), self.library.clone())
    }
}

async fn stop_server(server: Server, worker: Option<Worker>, graceful: bool) -> io::Result<()> {
    let stop = server.handle().stop(graceful);
    let (result, (), ()) = tokio::join!(server, stop, async {
        if let Some(worker) = worker {
            worker.stop().await;
        }
    });
    result
}

#[cfg(unix)]
async fn shutdown_signal() -> io::Result<()> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        result = tokio::signal::ctrl_c() => result,
        _ = terminate.recv() => Ok(()),
    }
}

#[cfg(not(unix))]
async fn shutdown_signal() -> io::Result<()> {
    tokio::signal::ctrl_c().await
}

pub async fn run(startup: StartupConfig, pool: DbPool) -> io::Result<()> {
    let (commands, mut command_rx) = mpsc::channel(4);
    let config = library::load(&pool).await.map_err(io::Error::other)?;
    let auth = Auth::new(&pool, startup.origin.clone())
        .await
        .map_err(io::Error::other)?;
    let listener = TcpListener::bind(startup.address).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("Could not listen on {}: {error}", startup.address),
        )
    })?;
    listener.set_nonblocking(true)?;
    let factory = ServerFactory {
        listener,
        startup: Data::new(startup),
        pool: Data::new(pool),
        auth: Data::new(auth),
        library: Data::new(Library::new(config.clone(), commands)),
    };
    let (mut server, gate) = factory.launch().await?;
    let mut worker = config.map(|config| factory.start_library(config));
    gate.0.store(true, Ordering::Release);
    println!(
        "Listening on {}. Open {}",
        factory.startup.address, factory.startup.origin
    );
    factory.auth.print_setup_code();

    let shutdown = shutdown_signal();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            result = &mut server => {
                if let Some(worker) = worker.take() {
                    worker.stop().await;
                }
                return result;
            }
            result = &mut shutdown => {
                let stopped = stop_server(server, worker.take(), true).await;
                result?;
                return stopped;
            }
            Some(command) = command_rx.recv() => match command {
                Command::Initialize(settings, response) => {
                    let result = library::insert(&factory.pool, settings).await;
                    if let Ok(config) = &result {
                        worker = Some(factory.start_library(config.clone()));
                    }
                    let _ = response.send(result);
                }
                Command::Restart { id, settings, revision } => {
                    println!("[restart] Stopping HTTP and library workers");
                    if let Err(error) = stop_server(server, worker.take(), true).await {
                        eprintln!("[restart] Previous HTTP server stopped with an error: {error}");
                    }
                    let launched = factory.launch().await;
                    let (replacement, gate) = match launched {
                        Ok(server) => server,
                        Err(error) => {
                            eprintln!("[restart] {error}");
                            factory.library.complete_restart(id, RestartStatus::Failed {
                                message: "Could not restart Loklang. Your settings were not saved.",
                            });
                            let recovered = factory.launch().await?;
                            server = recovered.0;
                            worker = factory.library.config().map(|config| factory.start_library(config));
                            recovered.1.0.store(true, Ordering::Release);
                            continue;
                        }
                    };
                    server = replacement;
                    match library::replace(&factory.pool, settings, revision).await {
                        Ok(config) => {
                            worker = Some(factory.start_library(config));
                            factory.library.complete_restart(id, RestartStatus::Succeeded);
                            println!("[restart] Library settings applied");
                        }
                        Err(error) => {
                            eprintln!("[restart] {error}");
                            worker = factory.library.config().map(|config| factory.start_library(config));
                            factory.library.complete_restart(id, RestartStatus::Failed {
                                message: "Could not apply the draft. Loklang restarted with the previous settings.",
                            });
                        }
                    }
                    gate.0.store(true, Ordering::Release);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[actix_web::test]
    async fn restart_can_stop_and_replace_a_server_on_the_same_listener() -> io::Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        listener.set_nonblocking(true)?;
        for _ in 0..2 {
            let server = HttpServer::new(App::new)
                .workers(1)
                .disable_signals()
                .listen(listener.try_clone()?)?
                .run();
            tokio::time::timeout(Duration::from_secs(5), stop_server(server, None, true)).await??;
        }
        Ok(())
    }
}
