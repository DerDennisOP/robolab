use robolab_bot_base::communication::BotCommunication;

#[cfg(test)]
mod tests;

mod communication_impl;

mod easy_client;
use easy_client::EasyMqttClient;

// WARN: DO NOT EDIT FUNCTION SIGNATURE.
// You can edit the body of this function however you want but the function signature MUST NOT be changed.
//
// This function and your Message type is the only public interface of this library.
pub fn create_communication() -> Box<dyn BotCommunication<M = communication_impl::Message>> {
    let ec = EasyMqttClient::new("", 8883, "username", "password", "XXX");
    let EasyMqttClient { client, connection } = ec;
    let comm = communication_impl::Communication::new(client, connection);
    Box::new(comm)
}

// WARN: DO NOT EDIT
// You can edit the message type however you want but this export and the type name MUST NOT be changed.
//
// The above function and your Message type is the only public interface of this library.
pub use communication_impl::Message;
