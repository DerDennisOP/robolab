#![deny(clippy::float_arithmetic)]
#![deny(clippy::float_cmp)]

use robolab_bot_base::communication::BotCommunication;

#[cfg(test)]
mod tests;

pub mod communication_impl;

mod easy_client;
use easy_client::EasyMqttClient;

// WARN: DO NOT EDIT FUNCTION SIGNATURE.
// You can edit the body of this function however you want but the function signature MUST NOT be changed.
//
// This function and your Message type is the only public interface of this library.
pub fn create_communication() -> Box<dyn BotCommunication<M = communication_impl::Message>> {
    let ec = EasyMqttClient::new(
        "mothership.inf.tu-dresden.de",
        8883,
        "002",
        "0dbP8ppcSj",
        "002",
    );
    let EasyMqttClient { client, connection } = ec;
    let mut comm = communication_impl::Communication::new(client, connection);

    comm.run().unwrap();
    Box::new(comm)
}

// WARN: DO NOT EDIT
// You can edit the message type however you want but this export and the type name MUST NOT be changed.
//
// The above function and your Message type is the only public interface of this library.
pub use communication_impl::Message;
