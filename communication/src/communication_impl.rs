use robolab_bot_base::{RlCommunication, communication::BotCommunication};
use rumqttc as mqtt;
use rumqttc::{Client, MqttOptions, Publish, QoS};
use serde::{Deserialize, Serialize};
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
    pub payload: Option<Payload>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message_Ready {
    pub from: String,
    #[serde(rename = "type")]
    pub message_type: MessageType,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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
        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::TestPlanet,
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
        let message = Message_Ready {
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
                    println!("--- MQTT MESSAGE RECEIVED ---");
                    println!("Topic: {}", publish.topic);
                    println!("Payload: {}", String::from_utf8_lossy(&publish.payload));

                    match self.parse_message(&publish.topic, &publish.payload) {
                        Ok(Some(message)) => {
                            //Eigenen Narchrichten ignorieren
                            if message.from == "client" {
                                continue;
                            }

                            println!("Parsed message: {:?}", message);

                            match message.message_type {
                                MessageType::Planet => {
                                    println!("Server requested PLANET");

                                    if let Some(payload) = message.payload {
                                        let planet = payload.planet_name;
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

                Ok(None) => {
                    // Keine Nachricht, weitermachen (Punkt für Aktivität anzeigen)
                    print!(".");
                    std::io::Write::flush(&mut std::io::stdout()).unwrap();
                }

                Err(e) => {
                    // Bei Fehlern nicht abbrechen, sondern kurz warten und weitermachen
                    eprintln!("\nReceive error: {:?} - retrying in 1 second...", e);
                    thread::sleep(Duration::from_secs(1));
                }
            }
        }

        Ok(())
    }

    /*
    pub fn run_test_planet(&mut self) {
        use std::time::Duration;

        //set Planet
        self.test_planet("Mebi").unwrap();
        println!("test planet sent");

        loop {
            match self.receive_message(Duration::from_millis(100)) {
                Ok(Some(publish)) => {
                    println!("Topic: {}", publish.topic);
                    println!("Payload: {}", String::from_utf8_lossy(&publish.payload));

                    match self.parse_message(&publish.topic, &publish.payload) {
                        Ok(Some(message)) => {
                            println!("MQTT message parsed: {:?}", message);
                        }
                        Ok(None) => {}
                        Err(err) => {
                            println!("MQTT message parse error: {:?}", err);
                        }
                    }
                }

                Ok(None) => {}
                Err(err) => {
                    println!("MQTT message receive error: {:?}", err);
                }
            }
        }
    }

     */
}
