use std::fmt::Error;
use std::io::ErrorKind;
// TODO: Convert the implementation to use bounded channels.
use crate::data::{Ticket, TicketDraft};
use crate::store::{TicketId, TicketStore};
use std::sync::mpsc::{sync_channel, Receiver, RecvError, Sender, SyncSender};

pub mod data;
pub mod store;

#[derive(Clone)]
pub struct TicketStoreClient {
    sender: SyncSender<Command>,
}

impl TicketStoreClient {
    pub fn insert(&self, draft: TicketDraft) -> Result<TicketId, std::io::Error> {
        let (response_sender, response_receiver) = sync_channel(10);
        let result = self.sender.send(Command::Insert {draft, response_channel:  response_sender});
        match result {
            Ok(..) => {
                let ticket_id = response_receiver.recv().unwrap();
                Ok(ticket_id.unwrap())
            },
            Err(e) => {
                Err(std::io::Error::new(ErrorKind::ConnectionAborted, e.to_string()))
            }
        }
    }

    pub fn get(&self, id: TicketId) -> Result<Option<Ticket>, std::io::Error> {
        let (response_sender, response_receiver) = sync_channel(10);
        let result = self.sender.send(Command::Get {id, response_channel:  response_sender});
        match result {
            Ok(..) => {
                let ticket = response_receiver.recv().unwrap();
                Ok(ticket.unwrap())
            },
            Err(e) => {
                Err(std::io::Error::new(ErrorKind::ConnectionAborted, e.to_string()))
            }
            
        }
    }
}

pub fn launch(capacity: usize) -> TicketStoreClient {
    let (sender, receiver) = sync_channel(10);
    std::thread::spawn(move || server(receiver));
    TicketStoreClient {
        sender
    }
}

enum Command {
    Insert {
        draft: TicketDraft,
        response_channel: SyncSender<Result<TicketId,Error>>,
    },
    Get {
        id: TicketId,
        response_channel: SyncSender<Result<Option<Ticket>, Error>>,
    },
}

pub fn server(receiver: Receiver<Command>) {
    let mut store = TicketStore::new();
    loop {
        match receiver.recv() {
            Ok(Command::Insert {
                draft,
                response_channel,
            }) => {
                let id = store.add_ticket(draft);
                let _ = response_channel.send(Ok(id));
            }
            Ok(Command::Get {
                id,
                response_channel,
            }) => {
                let ticket = store.get(id);
                let _ = response_channel.send(Ok(ticket.cloned()));
            }
            Err(_) => {
                // There are no more senders, so we can safely break
                // and shut down the server.
                break;
            }
        }
    }
}
