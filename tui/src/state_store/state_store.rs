use std::time::Duration;
use std::process::Command;

use anyhow::Context;
use comms::{
    command,
    transport::{
        self,
        client::{CommandWriter, EventStream},
    },
};
use tokio::{
    net::TcpStream,
    sync::{
        broadcast,
        mpsc::{self, UnboundedReceiver, UnboundedSender},
    },
};
use tokio_stream::StreamExt;

use crate::{Interrupted, Terminator};

use super::{action::Action, State};

pub struct StateStore {
    state_tx: UnboundedSender<State>,
}

impl StateStore {
    pub fn new() -> (Self, UnboundedReceiver<State>) {
        let (state_tx, state_rx) = mpsc::unbounded_channel::<State>();

        (StateStore { state_tx }, state_rx)
    }
}
use ssh2::Channel;
use std::io::Read; // needed for read_to_string
type ServerHandle = ssh2::Channel;

async fn create_server_handle(user: &str, ip: &str, pw: &str) -> anyhow::Result<ServerHandle> {
    // todo convert to ssh...
    let stream = TcpStream::connect([ip, ":22"].concat()).await?;
    let channel = transport::client::ssh_channel(stream, user, pw);

    Ok(channel)
}

impl StateStore {
    pub async fn main_loop(
        self,
        mut terminator: Terminator,
        mut action_rx: UnboundedReceiver<Action>,
        mut interrupt_rx: broadcast::Receiver<Interrupted>,
    ) -> anyhow::Result<Interrupted> {
        let mut opt_server_handle: Option<ServerHandle> = None;
        let mut state = State::default();

        // the initial state once
        self.state_tx.send(state.clone())?;

        let mut ticker = tokio::time::interval(Duration::from_secs(1));

        let result = loop {
            if let Some(channel) = opt_server_handle.as_mut() {
                tokio::select! {
                    // Handle the server events as they come in
                    // Commenting out for now - reference 
                    // https://stackoverflow.com/questions/76084549/how-to-read-stdout-err-stream-of-continuous-process-with-tokio-rust-and-pass
                    // to re-add for trace data streaming
                    /*maybe_event = event_stream.next() => match maybe_event {
                        Some(Ok(event)) => {
                            state.handle_server_event(&event);
                        },
                        // server disconnected, we need to reset the state
                        None => {
                            opt_server_handle = None;
                            state = State::default();
                        },
                        _ => (),
                    },*/
                    // Handle the actions coming from the UI
                    // and process them to do async operations
                    Some(action) = action_rx.recv() => match action {
                        Action::Exit => {
                            let _ = terminator.terminate(Interrupted::UserInt);

                            break Interrupted::UserInt;
                        },
                        _ => (),
                    },
                    // Tick to terminate the select every N milliseconds
                    _ = ticker.tick() => {
                        state.tick_timer();
                    },
                    // Catch and handle interrupt signal to gracefully shutdown
                    Ok(interrupted) = interrupt_rx.recv() => {
                        break interrupted;
                    }
                }
            } else {
                tokio::select! {
                    Some(action) = action_rx.recv() => match action {
                        Action::ConnectToServerRequest { user, ip, pw } => {
                            state.mark_connection_request_start();
                            // emit event to re-render any part depending on the connection status
                            self.state_tx.send(state.clone())?;

                            match create_server_handle(&user, &ip, &pw).await {
                                Ok(server_handle) => {
                                    // set the server handle and change status for further processing
                                    let _ = opt_server_handle.insert(server_handle);

                                    opt_server_handle.as_mut().expect("Invalid SSH Channel").exec("lscpu").unwrap();
                                    let mut cpu_data = String::new();
                                    opt_server_handle.as_mut().expect("Invalid SSH Channel").read_to_string(&mut cpu_data).unwrap();
                                    state.set_device_data(String::from("cpu"), cpu_data);

                                    state.process_connection_request_result(Ok([user, String::from("@"), ip].concat()));
                                    // ticker needs to be resetted to avoid showing time spent inputting and connecting to the server address
                                    ticker.reset();
                                },
                                Err(err) => {
                                    state.process_connection_request_result(Err(err));
                                }
                            }
                        },
                        Action::UseHostRequest => {
                            self.state_tx.send(state.clone())?;
                            // todo: lscpu for windows
                            // todo: err handling
                            let output = if cfg!(target_os = "windows") {
                                state.set_connection_local(String::from("windows"));
                                Command::new("cmd")
                                    .args(["/C", "echo hello"])
                                    .output()
                                    .expect("failed to execute process")
                            } else {
                                state.set_connection_local(String::from("linux"));
                                Command::new("sh")
                                    .arg("-c")
                                    .arg("lscpu")
                                    .output()
                                    .expect("failed to execute process")
                            };
                            
                            state.set_device_data(String::from("cpu"), String::from_utf8(output.stdout).unwrap());
                            ticker.reset();
                        },
                        Action::Exit => {
                            let _ = terminator.terminate(Interrupted::UserInt);

                            break Interrupted::UserInt;
                        },
                        _ => (),
                    },
                    // Catch and handle interrupt signal to gracefully shutdown
                    Ok(interrupted) = interrupt_rx.recv() => {
                        break interrupted;
                    }
                }
            }

            self.state_tx.send(state.clone())?;
        };

        Ok(result)
    }
}
