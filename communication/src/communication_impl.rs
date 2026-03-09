use robolab_bot_base::{RlCommunication, communication::BotCommunication};
use rumqttc as mqtt;
use rumqttc::{Client, MqttOptions, Publish, QoS};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::json;
use std::fmt::Formatter;
use std::thread;
use std::time::Duration;
use std::{fmt, time};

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
    pub payload: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageReady {
    pub from: String,
    #[serde(rename = "type")]
    pub message_type: MessageType,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MessageType {
    TestPlanet,
    Planet,
    Ready,
    TargetReached,
    ExplorationCompleted,
    PathSelect,
    Path,
    PathUnveiled,
    Target,
    Notice,
    Done,
}

#[derive(Debug)]
pub enum EasyError {
    Connection(mqtt::ConnectionError),
    Recv(mqtt::RecvError),
    RecvTimeout(mqtt::RecvTimeoutError),
}

impl fmt::Display for EasyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for EasyError {}

impl BotCommunication for Communication {
    type M = Message;
    fn receive_message(
        &mut self,
        timeout: std::time::Duration,
    ) -> Result<Option<mqtt::Publish>, Box<dyn core::error::Error>> {
        use mqtt::{Event, Incoming, Outgoing};
        use tracing::*;

        let received_data = self
            .connection
            .recv_timeout(timeout)
            .map_err(EasyError::RecvTimeout)?;
        let event = received_data.map_err(EasyError::Connection)?;

        match event {
            Event::Incoming(Incoming::Publish(mqtt_msg)) => {
                trace!("raw {mqtt_msg:?}");

                return Ok(Some(mqtt_msg));
            }

            Event::Outgoing(Outgoing::PingReq | Outgoing::PingResp)
            | Event::Incoming(Incoming::PingReq | Incoming::PingResp) => {
                return Ok(None);
            }

            event => trace!("rumqttc: received event: {:?}", event),
        }
        Ok(None)
    }

    fn parse_message(
        &mut self,
        topic: &str,
        mqtt_payload: &[u8],
    ) -> Result<Option<Self::M>, Box<dyn core::error::Error>> {
        let message: Message = serde_json::from_slice(mqtt_payload)?;

        //ignore sent message
        if message.from == "client" {
            return Ok(None);
        }

        Ok(Some(message))
    }

    fn subscribe(&mut self, topic: &str) -> Result<(), Box<dyn core::error::Error>> {
        self.client.subscribe(topic, QoS::ExactlyOnce)?;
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
            .publish(topic, QoS::ExactlyOnce, false, payload)?;
        Ok(())
    }
}

impl Communication {
    /// Initializes communication module, connect to server, subscribe, etc.
    pub(crate) fn new(client: mqtt::Client, connection: mqtt::Connection) -> Self {
        Self { client, connection }
    }

    fn test_planet(&mut self, planet_name: &str) -> Result<(), Box<dyn core::error::Error>> {
        let payload = json!({"planetName": planet_name
        });

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::TestPlanet,
            payload: Some(payload),
        };

        let message_payload = serde_json::to_string(&message).unwrap();
        println!("Sending: {}", message_payload);

        self.client
            .publish("explorer/002", QoS::ExactlyOnce, false, message_payload)?;
        Ok(())
    }

    pub fn subscribe_explorer(&mut self) -> Result<(), Box<dyn core::error::Error>> {
        self.client.subscribe("explorer/002", QoS::ExactlyOnce)?;
        Ok(())
    }

    pub fn subscribe_planet(
        &mut self,
        planet_name: &str,
    ) -> Result<(), Box<dyn core::error::Error>> {
        let topic = format!("planet/{}/{}", planet_name, "002");

        self.client.subscribe(&topic, QoS::ExactlyOnce)?;
        Ok(())
    }

    pub fn send_ready(&mut self) -> Result<(), Box<dyn core::error::Error>> {
        let message = MessageReady {
            from: "client".into(),
            message_type: MessageType::Ready,
        };

        let payload = serde_json::to_string(&message)?;

        println!("SENDING READY");
        println!("Topic: explorer/002");
        println!("Payload JSON: {}", payload);

        self.client
            .publish("explorer/002", QoS::ExactlyOnce, false, payload)?;
        Ok(())
    }

    pub fn send_target_message(
        &mut self,
        group: &str,
        message_type: MessageType,
        text: &str,
    ) -> Result<(), Box<dyn core::error::Error>> {
        let payload = serde_json::json!({
            "message": text
        });

        let message = Message {
            from: "client".to_string(),
            message_type,
            payload: Some(payload),
        };

        let payload_json = serde_json::to_string(&message)?;
        let topic = format!("explorer/{}", group);

        self.client
            .publish(&topic, QoS::ExactlyOnce, true, payload_json)?;
        Ok(())
    }

    pub fn send_target_reached(
        &mut self,
        group: &str,
        text: &str,
    ) -> Result<(), Box<dyn core::error::Error>> {
        self.send_target_message(group, MessageType::TargetReached, text)
    }

    pub fn send_exploration_completed(
        &mut self,
        group: &str,
        text: &str,
    ) -> Result<(), Box<dyn core::error::Error>> {
        self.send_target_message(group, MessageType::ExplorationCompleted, text)
    }

    pub fn send_path_select(
        &mut self,
        planet: &str,
        start_x: i32,
        start_y: i32,
        start_direction: i32,
    ) -> Result<(), Box<dyn core::error::Error>> {
        let payload = serde_json::json!({
            "startX": start_x,
            "startY": start_y,
            "startDirection": start_direction
        });

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::PathSelect,
            payload: Some(payload),
        };

        let payload = serde_json::to_string(&message)?;
        let topic = format!("planet/{}/002", planet);

        println!("Sending pathSelect {}", payload);
        self.client
            .publish(&topic, QoS::ExactlyOnce, false, payload)?;
        Ok(())
    }

    pub fn send_path(
        &mut self,
        planet: &str,
        start_x: i32,
        start_y: i32,
        start_direction: i32,
        end_x: i32,
        end_y: i32,
        end_direction: i32,
        path_status: &i32,
    ) -> Result<(), Box<dyn core::error::Error>> {
        let payload = serde_json::json!({
            "startX": start_x,
            "startY": start_y,
            "startDirection": start_direction,
            "endX": end_x,
            "endY": end_y,
            "endDirection": end_direction,
            "pathStatus": path_status
        });

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::Path,
            payload: Some(payload),
        };

        let payload = serde_json::to_string(&message)?;
        let topic = format!("planet/{}/002", planet);

        self.client
            .publish(&topic, QoS::ExactlyOnce, false, payload)?;
        Ok(())
    }

    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        use std::time::Duration;

        println!("Starting communication");

        // subscribe explorer
        println!("Subscribing explorer...");
        self.subscribe_explorer()?;

        // send ready
        println!("Sending READY...");
        self.send_ready()?;

        println!("Waiting for server...");

        loop {
            match self.receive_message(Duration::from_millis(5000)) {
                Ok(Some(publish)) => {
                    println!("MQTT MESSAGE RECEIVED");
                    println!("Topic: {}", publish.topic);
                    println!("Payload: {}", String::from_utf8_lossy(&publish.payload));

                    match self.parse_message(&publish.topic, &publish.payload) {
                        Ok(Some(message)) => {
                            if message.from == "client" {
                                continue;
                            }

                            println!("Parsed message: {:?}", message);

                            match message.message_type {
                                MessageType::Planet => {
                                    println!("Server requested PLANET");

                                    if let Some(payload) = message.payload {
                                        let planet = payload
                                            .get("planetName")
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("");

                                        println!("Planet: {}", planet);

                                        self.subscribe_planet(&planet)?;
                                    }
                                }

                                MessageType::Target => {
                                    println!("Target received");
                                }

                                MessageType::Path => {
                                    println!("Path received");
                                }

                                MessageType::Notice => {
                                    println!("Notice received");
                                }

                                _ => {
                                    println!("Unhandled message: {:?}", message.message_type);
                                }
                            }
                        }

                        Ok(None) => {}

                        Err(e) => {
                            println!("Parse error: {:?}", e);
                        }
                    }
                }

                Ok(None) => {}

                Err(_) => {}
            }
        }
        Ok(())
    }
}
