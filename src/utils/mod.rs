pub mod formatting;
pub mod static_resolver;

use std::{collections::HashSet, time::Duration};

use tokio::sync::mpsc;
use tokio::time::sleep;

enum Message {
    Push(String),
    Ready(String),
}

#[derive(Clone)]
pub struct DebounceQueue {
    tx: mpsc::UnboundedSender<Message>,
}

impl DebounceQueue {
    pub fn new(delay: Duration) -> (Self, mpsc::UnboundedReceiver<String>) {
        let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
        let (ready_tx, ready_rx) = mpsc::unbounded_channel::<String>();

        let timer_tx = tx.clone();

        tokio::spawn(async move {
            let mut pending = HashSet::new();

            loop {
                let msg = tokio::select! {
                    _ = ready_tx.closed() => break,
                    Some(msg) = rx.recv() => msg,
                };
                match msg {
                    Message::Push(item) => {
                        if pending.insert(item.clone()) {
                            let tx = timer_tx.clone();

                            tokio::spawn(async move {
                                sleep(delay).await;
                                let _ = tx.send(Message::Ready(item));
                            });
                        }
                    }
                    Message::Ready(item) => {
                        pending.remove(&item);
                        let _ = ready_tx.send(item);
                    }
                }
            }
        });

        (Self { tx }, ready_rx)
    }

    pub fn push(&self, item: impl Into<String>) -> Result<(), String> {
        self.tx
            .send(Message::Push(item.into()))
            .map_err(|e| match e.0 {
                Message::Push(item) | Message::Ready(item) => item,
            })
    }
}
