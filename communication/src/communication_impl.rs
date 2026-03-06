use robolab_bot_base::{RlCommunication, communication::BotCommunication};
use rumqttc as mqtt;
use rumqttc::{Client, MqttOptions, Publish, QoS};
use serde::Serialize;
#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

/// Class to hold the MQTT client communication
/// Feel free to add functions, remove fields, or update the constructor to
/// satisfy the requirements and thereby solve the task according to the specifications
#[derive(RlCommunication)]
pub(super) struct Communication {
    client: mqtt::Client,
    connection: mqtt::Connection,
}

// WARN: You can edit this message type however you want but **the type name and visibility MUST NOT be changed**.
//
// Your Message type is part of the public interface of this library.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Message {
    pub from: String,
    #[serde(rename = "type")]
    pub message_type: String,
    pub payload: Payload,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Payload {
    pub planetName: String,
}

impl BotCommunication for Communication {
    type M = Message;
    fn receive_message(
        &mut self,
        timeout: std::time::Duration,
    ) -> Result<Option<mqtt::Publish>, Box<dyn core::error::Error>> {
        unimplemented!("Communication::receive_message(timeout={timeout:?})")
    }

    fn parse_message(
        &mut self,
        topic: &str,
        mqtt_payload: &[u8],
    ) -> Result<Option<Self::M>, Box<dyn core::error::Error>> {
        // let message: Message = serde_json::from_slice(mqtt_payload)?;

        unimplemented!("Communication::on_message(topic={topic:?}, mqtt_payload={mqtt_payload:?})")
    }

    fn subscribe(&mut self, topic: &str) -> Result<(), Box<dyn core::error::Error>> {
        unimplemented!("Communication::subscribe(topic={topic:?})")
    }

    fn unsubscribe(&mut self, topic: &str) -> Result<(), Box<dyn core::error::Error>> {
        unimplemented!("Communication::unsubscribe(topic={topic:?})")
    }

    fn publish(
        &mut self,
        topic: &str,
        payload: Vec<u8>,
    ) -> Result<(), Box<dyn core::error::Error>> {
        self.client
            .publish(topic, QoS::AtLeastOnce, false, payload)?;
        Ok(())
    }
}

impl Communication {
    /// Initializes communication module, connect to server, subscribe, etc.
    pub(crate) fn new(client: mqtt::Client, connection: mqtt::Connection) -> Self {
        Self { client, connection }
    }

    fn test_planet(&mut self, planet_name: &str) -> Result<(), Box<dyn core::error::Error>> {
        let message = Message {
            from: "client".to_string(),
            message_type: "testPlanet".to_string(),
            payload: Payload {
                planetName: planet_name.to_string(),
            },
        };

        let message_payload = serde_json::to_string(&message).unwrap();

        self.client
            .publish("explorer/002", QoS::AtLeastOnce, true, message_payload)?;
        Ok(())
    }
}
