use crate::easy_client::EasyMqttClient;
use bus::bus_impl::{BusIntent, BusState};
use bus::cmp::*;
use bus::markers::{CommPath, CommPathSelect, CommSendReady};
use bus::pipeline_impl::{PipeStep, Pipeline};
use robolab_bot_base::{RlCommunication, communication::BotCommunication};
use rumqttc as mqtt;
use rumqttc::{Client, MqttOptions, Publish, QoS};
use rumqttc::{Event, Incoming, Outgoing};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::json;
use std::fmt;
use std::marker::PhantomData;
use std::time::Duration;

#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

/// Class to hold the MQTT client communication
/// Feel free to add functions, remove fields, or update the constructor to
/// satisfy the requirements and thereby solve the task according to the specifications
#[derive(RlCommunication)]
pub struct Communication {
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
        _topic: &str,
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
        /*
        while let Ok(Ok(event)) = self.connection.recv_timeout(Duration::from_millis(500)) {
            match event {
                Event::Incoming(Incoming::Publish(_)) => break,
                _ => (),
            }
        }

         */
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
        //let _ = self.receive_message(Duration::from_millis(500));

        self.client
            .publish(topic, QoS::ExactlyOnce, false, payload)?;
        Ok(())
    }
}

impl Default for Communication {
    fn default() -> Self {
        Self::new()
    }
}
impl Communication {
    /// Initializes communication module, connect to server, subscribe, etc.
    pub fn new() -> Self {
        let ec = EasyMqttClient::new(
            "mothership.inf.tu-dresden.de",
            8883,
            "002",
            "0dbP8ppcSj",
            "002",
        );
        let EasyMqttClient { client, connection } = ec;

        Self { client, connection }
    }

    pub fn test_planet(&mut self, planet_name: &str) -> Result<(), Box<dyn core::error::Error>> {
        let payload = json!({"planetName": planet_name});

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

    pub fn send_ready<M>(&mut self, p: Pipeline<M>) -> Pipeline<(CommSendReady, M)>
    where
        M: NotIn<CommSendReady>,
    {
        if !p.state.communication_status.send_ready {
            return Pipeline::resolve(p);
        }
        let message = MessageReady {
            from: "client".into(),
            message_type: MessageType::Ready,
        };

        let payload = serde_json::to_string(&message).unwrap();

        self.client
            .publish("explorer/002", QoS::ExactlyOnce, false, payload)
            .unwrap();

        Pipeline::resolve(p)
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

    pub fn send_path_select<M, I>(&mut self, p: Pipeline<M>) -> Pipeline<(CommPathSelect, M)>
    where
        M: NotIn<CommPathSelect> + Contains<CommSendReady, I>,
    {
        if p.state.communication_status.send_path_select.is_none() {
            return Pipeline::resolve(p);
        }
        let send_data = p.state.communication_status.send_path_select.unwrap();

        let payload = serde_json::json!({
            "startX": send_data.start.0,
            "startY": send_data.start.1,
            "startDirection": send_data.start_direction
        });

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::PathSelect,
            payload: Some(payload),
        };

        let payload = serde_json::to_string(&message).unwrap();
        let topic = format!("planet/{}/002", p.state.planet_name);

        println!("Sending pathSelect {}", payload);
        self.client
            .publish(&topic, QoS::ExactlyOnce, false, payload)
            .unwrap();

        Pipeline::resolve(p)
    }

    pub fn send_path<M, I>(&mut self, p: Pipeline<M>) -> Pipeline<(CommPath, M)>
    where
        M: NotIn<CommPath> + Contains<CommSendReady, I>,
    {
        if p.state.communication_status.send_path.is_none() {
            return Pipeline::resolve(p);
        }
        let send_data = p.state.communication_status.send_path.unwrap();

        let payload = serde_json::json!({
            "startX": send_data.start.0,
            "startY": send_data.start.1,
            "startDirection": send_data.start_direction,
            "endX": send_data.end.0,
            "endY": send_data.end.1,
            "endDirection": send_data.end_direction,
            "pathStatus": send_data.path_status
        });

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::Path,
            payload: Some(payload),
        };

        let payload = serde_json::to_string(&message).unwrap();
        let topic = format!("planet/{}/002", p.state.planet_name);

        self.client
            .publish(&topic, QoS::ExactlyOnce, false, payload)
            .unwrap();

        Pipeline::resolve(p)
    }

    pub fn parse_path_unveiled_payload(
        payload: &Value,
    ) -> (i32, i32, i32, i32, i32, i32, String, i32) {
        let start_x = payload.get("startX").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let start_y = payload.get("startY").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let start_direction = payload
            .get("startDirection")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;
        let end_x = payload.get("endX").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let end_y = payload.get("endY").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        let end_direction = payload
            .get("endDirection")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;
        let status = payload
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("free")
            .to_string();
        let weight = payload
            .get("pathWeight")
            .and_then(|v| v.as_i64())
            .unwrap_or(-1) as i32;

        (
            start_x,
            start_y,
            start_direction,
            end_x,
            end_y,
            end_direction,
            status,
            weight,
        )
    }

    pub fn parse_target_payload(payload: &Value) -> Option<(i32, i32)> {
        let x = payload.get("targetX")?.as_i64()? as i32;
        let y = payload.get("targetY")?.as_i64()? as i32;
        Some((x, y))
    }
}
