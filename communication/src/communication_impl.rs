use robolab_bot_base::{RlCommunication, communication::BotCommunication};
use rumqttc as mqtt;
use rumqttc::{Client, MqttOptions, Publish, QoS};
use serde::{Deserialize, Serialize};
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub from: String,
    #[serde(rename = "type")]
    pub message_type: MessageType,
    pub payload: Option<Payload>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Payload {
    pub planet_name: String,
    pub message: Option<String>,
    pub start_x: Option<i32>,
    pub start_y: Option<i32>,
    pub start_orientation: Option<i32>,
    pub target_x: Option<i32>,
    pub target_y: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MessageType {
    testPlanet,
    ready,
    targetReached,
    explorationCompleted,
    pathSelect,
    path,
    pathUnveiled,
    target,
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
        let message: Message = serde_json::from_slice(mqtt_payload)?;
        Ok(Some(message))
    }

    fn subscribe(&mut self, topic: &str) -> Result<(), Box<dyn core::error::Error>> {
        self.client.subscribe(topic, QoS::AtLeastOnce)?;
        Ok(())
    }

    fn unsubscribe(&mut self, topic: &str) -> Result<(), Box<dyn core::error::Error>> {
        self.client.unsubscribe(topic)?;
        Ok(())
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
            message_type: MessageType::testPlanet,
            payload: Some(Payload {
                planet_name: planet_name.to_string(),
                message: None,
                start_x: None,
                start_y: None,
                start_orientation: None,
                target_x: None,
                target_y: None,
            }),
        };

        let message_payload = serde_json::to_string(&message).unwrap();

        self.client
            .publish("explorer/002", QoS::AtLeastOnce, true, message_payload)?;
        Ok(())
    }
}
