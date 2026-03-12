use crate::easy_client::EasyMqttClient;
use bus::bus::{
    BotMovementStatus, BusPriority, MessagePathReceived, MessageTarget, TargetMessageType,
};
use bus::cmp::*;
use bus::markers::{
    CommPath, CommPathSelect, CommReceiveMessage, CommSendReady, CommTargetMessage, CommTestPlanet,
    MapUpdate,
};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::planet::Direction;
use robolab_bot_base::{RlCommunication, communication::BotCommunication};
use rumqttc as mqtt;
use rumqttc::{Event, Incoming, Outgoing, Publish, QoS};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::json;
use std::fmt;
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

#[derive(Clone, Debug)]
pub enum IncomingMessage {
    Path {
        start_x: i32,
        start_y: i32,
        start_direction: i32,
        end_x: i32,
        end_y: i32,
        end_direction: i32,
        status: String,
        weight: i32,
    },
    PathUnveiled {
        start_x: i32,
        start_y: i32,
        start_direction: i32,
        end_x: i32,
        end_y: i32,
        end_direction: i32,
        status: String,
        weight: i32,
    },
    Target {
        x: i32,
        y: i32,
    },
    PathSelect {
        start_direction: i32,
    },
    Planet {
        name: String,
        start_x: i32,
        start_y: i32,
        orientation: Direction,
    },
    Done {
        message: String,
    },
}

#[derive(Debug)]
pub enum EasyError {
    Client(mqtt::ClientError),
    Connection(mqtt::ConnectionError),
    Recv(mqtt::RecvError),
    RecvTimeout(mqtt::RecvTimeoutError),
}

impl fmt::Display for EasyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

fn direction_to_i32(dir: Direction) -> i32 {
    match dir {
        Direction::North => 0,
        Direction::East => 90,
        Direction::South => 180,
        Direction::West => 270,
    }
}

fn direction_from_i32(value: i32) -> Direction {
    match value {
        0 => Direction::North,
        90 => Direction::East,
        180 => Direction::South,
        270 => Direction::West,
        _ => Direction::North,
    }
}

impl std::error::Error for EasyError {}

impl BotCommunication for Communication {
    type M = Message;
    fn receive_message(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<Publish>, Box<dyn core::error::Error>> {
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
        while let Ok(Ok(event)) = self.connection.recv_timeout(Duration::from_millis(500)) {
            match event {
                Event::Incoming(Incoming::Publish(_)) => panic!("Found unhandled Message!"),
                Event::Outgoing(Outgoing::Publish(_)) => panic!("Found unhandled Publish!"),
                Event::Outgoing(Outgoing::Subscribe(_)) => panic!("Found unhandled Subscribe!"),
                _ => (),
            }
        }
        self.client
            .subscribe(topic, mqtt::QoS::ExactlyOnce)
            .map_err(EasyError::Client)?;
        while let Ok(Ok(event)) = self.connection.recv() {
            match event {
                Event::Incoming(Incoming::Publish(_)) => panic!("Found unhandled Message!"),
                Event::Outgoing(Outgoing::Publish(_)) => panic!("Found unhandled Publish!"),
                Event::Outgoing(Outgoing::Subscribe(_)) => break,
                _ => (),
            }
        }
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
        while let Ok(Ok(event)) = self.connection.recv_timeout(Duration::from_millis(500)) {
            match event {
                Event::Incoming(Incoming::Publish(_)) => panic!("Found unhandled Message!"),
                Event::Outgoing(Outgoing::Subscribe(_)) => panic!("Found unhandled Subscribe!"),
                Event::Outgoing(Outgoing::Publish(_)) => panic!("Found unhandled Publish!"),
                _ => (),
            }
        }

        self.client
            .publish(topic, mqtt::QoS::ExactlyOnce, false, payload)
            .map_err(EasyError::Client)?;
        while let Ok(Ok(event)) = self.connection.recv_timeout(Duration::from_millis(500)) {
            match event {
                Event::Incoming(Incoming::Publish(_)) => panic!("Found unhandled Message!"),
                Event::Outgoing(Outgoing::Subscribe(_)) => panic!("Found unhandled Subscribe!"),
                Event::Outgoing(Outgoing::Publish(_)) => break,
                _ => (),
            }
        }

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

    pub fn test_planet<M, I2>(&mut self, mut p: Pipeline<M>) -> Pipeline<(CommTestPlanet, M)>
    where
        M: NotIn<CommTestPlanet> + Contains<MapUpdate, I2>,
    {
        if !p.state.communication_status.send_test_planet {
            return Pipeline::resolve(p);
        }

        let payload = json!({"planetName": str::from_utf8(p.state.init.name.as_slice()).unwrap().trim_matches(char::from(0))});

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::TestPlanet,
            payload: Some(payload),
        };

        let message_payload = serde_json::to_string(&message).unwrap();
        // println!("Sending: {}", message_payload);

        self.client
            .publish("explorer/002", QoS::ExactlyOnce, false, message_payload)
            .unwrap();

        p.state.communication_status.send_test_planet = false;
        p.state.communication_status.receive_message = true;

        Pipeline::resolve(p)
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
        // println!("Topic: {}", topic);

        self.client.subscribe(&topic, QoS::ExactlyOnce)?;
        Ok(())
    }

    pub fn send_ready<M, I2>(&mut self, mut p: Pipeline<M>) -> Pipeline<(CommSendReady, M)>
    where
        M: NotIn<CommSendReady> + Contains<MapUpdate, I2>,
    {
        if !p.state.communication_status.send_ready {
            return Pipeline::resolve(p);
        }

        let message = MessageReady {
            from: "client".into(),
            message_type: MessageType::Ready,
        };

        let payload = serde_json::to_string(&message).unwrap();

        // println!("Sending: {}", payload);

        self.client
            .publish("explorer/002", QoS::ExactlyOnce, false, payload)
            .unwrap();

        p.state.communication_status.send_ready = false;
        p.state.communication_status.receive_message = true;
        p.state.movement_status = BotMovementStatus::ScanningNode;

        Pipeline::resolve(p)
    }

    pub fn send_target_message<M, I1, I2, I3>(
        &mut self,
        mut p: Pipeline<M>,
    ) -> Pipeline<(CommTargetMessage, M)>
    where
        M: NotIn<CommTargetMessage>
            + Contains<CommSendReady, I1>
            + Contains<CommReceiveMessage, I2>
            + Contains<MapUpdate, I3>,
    {
        if p.state.communication_status.send_target_message.is_none() {
            return Pipeline::resolve(p);
        }

        let msg = p
            .state
            .communication_status
            .send_target_message
            .as_ref()
            .unwrap();

        let payload = serde_json::json!({
            "message": str::from_utf8(msg.text.as_slice()).unwrap().trim_matches(char::from(0))
        });

        let message_type = match msg.message_type {
            TargetMessageType::TargetReached => MessageType::TargetReached,
            TargetMessageType::ExplorationCompleted => MessageType::ExplorationCompleted,
        };

        let message = Message {
            from: "client".to_string(),
            message_type,
            payload: Some(payload),
        };

        let payload_json = serde_json::to_string(&message).unwrap();

        self.client
            .publish("explorer/002", QoS::ExactlyOnce, false, payload_json)
            .unwrap();

        p.state.communication_status.send_target_message = None;
        p.state.communication_status.receive_message = true;

        Pipeline::resolve(p)
    }

    pub fn send_target_reached<M>(p: &mut Pipeline<M>, text: &str) {
        p.state.communication_status.send_target_message = Some(MessageTarget {
            message_type: TargetMessageType::TargetReached,
            text: text.as_bytes().try_into().unwrap(),
        });
    }

    pub fn send_exploration_completed<M>(p: &mut Pipeline<M>, text: &str) {
        p.state.communication_status.send_target_message = Some(MessageTarget {
            message_type: TargetMessageType::ExplorationCompleted,
            text: text.as_bytes().try_into().unwrap(),
        });
    }

    pub fn send_path_select<M, I1, I2, I3>(
        &mut self,
        mut p: Pipeline<M>,
    ) -> Pipeline<(CommPathSelect, M)>
    where
        M: NotIn<CommPathSelect>
            + Contains<CommSendReady, I1>
            + Contains<CommReceiveMessage, I2>
            + Contains<MapUpdate, I3>,
    {
        if p.state.communication_status.send_path_select.is_none() {
            return Pipeline::resolve(p);
        }
        if !p.state.communication_status.subscribe_planet {
            return Pipeline::resolve(p);
        }

        let send_data = p.state.communication_status.send_path_select.unwrap();

        let payload = serde_json::json!({
            "startX": send_data.start.0.0,
            "startY": send_data.start.0.1,
            "startDirection": direction_to_i32(send_data.start.1)
        });

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::PathSelect,
            payload: Some(payload),
        };

        let payload = serde_json::to_string(&message).unwrap();
        let topic = format!(
            "planet/{}/002",
            str::from_utf8(p.state.init.name.as_slice())
                .unwrap()
                .trim_matches(char::from(0))
        );

        println!("Sending pathSelect: {}", payload);
        // println!("Topic: {}", topic);
        self.client
            .publish(&topic, QoS::ExactlyOnce, false, payload)
            .unwrap();

        p.state.communication_status.receive_message = true;

        Pipeline::resolve(p)
    }

    pub fn send_path<M, I1, I2, I3>(&mut self, mut p: Pipeline<M>) -> Pipeline<(CommPath, M)>
    where
        M: NotIn<CommPath>
            + Contains<CommSendReady, I1>
            + Contains<CommReceiveMessage, I2>
            + Contains<MapUpdate, I3>,
    {
        if p.state.communication_status.send_path.is_none() {
            return Pipeline::resolve(p);
        }

        if !p.state.communication_status.subscribe_planet {
            return Pipeline::resolve(p);
        }

        let send_data = p.state.communication_status.send_path.unwrap();

        let path_status = match send_data.is_blocked {
            true => "blocked",
            false => "free",
        };

        let payload = serde_json::json!({
            "startX": send_data.start.0.0,
            "startY": send_data.start.0.1,
            "startDirection": direction_to_i32(send_data.start.1),
            "endX": send_data.end.0.0,
            "endY": send_data.end.0.1,
            "endDirection": direction_to_i32(send_data.end.1),
            "pathStatus": path_status
        });

        let message = Message {
            from: "client".to_string(),
            message_type: MessageType::Path,
            payload: Some(payload),
        };

        let payload = serde_json::to_string(&message).unwrap();
        println!("Sending: {}", payload);
        let topic = format!(
            "planet/{}/002",
            str::from_utf8(p.state.init.name.as_slice())
                .unwrap()
                .trim_matches(char::from(0))
        );

        self.client
            .publish(&topic, QoS::ExactlyOnce, false, payload)
            .unwrap();

        p.state.communication_status.send_path = None;
        p.state.communication_status.receive_message = true;
        Pipeline::resolve(p)
    }

    pub fn parse_incoming(&self, message: &Message) -> Option<IncomingMessage> {
        let payload = message.payload.as_ref()?;

        match message.message_type {
            MessageType::Path => Some(IncomingMessage::Path {
                start_x: payload.get("startX").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                start_y: payload.get("startY").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                start_direction: payload
                    .get("startDirection")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                end_x: payload.get("endX").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                end_y: payload.get("endY").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                end_direction: payload
                    .get("endDirection")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                status: payload
                    .get("pathStatus")
                    .and_then(|v| v.as_str())
                    .unwrap_or("free")
                    .to_string(),
                weight: payload
                    .get("pathWeight")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(-1) as i32,
            }),
            MessageType::PathUnveiled => Some(IncomingMessage::PathUnveiled {
                start_x: payload.get("startX").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                start_y: payload.get("startY").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                start_direction: payload
                    .get("startDirection")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                end_x: payload.get("endX").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                end_y: payload.get("endY").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                end_direction: payload
                    .get("endDirection")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
                status: payload
                    .get("pathStatus")
                    .and_then(|v| v.as_str())
                    .unwrap_or("free")
                    .to_string(),
                weight: payload
                    .get("pathWeight")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(-1) as i32,
            }),
            MessageType::Target => Some(IncomingMessage::Target {
                x: payload.get("targetX").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                y: payload.get("targetY").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            }),
            MessageType::PathSelect => Some(IncomingMessage::PathSelect {
                start_direction: payload
                    .get("startDirection")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32,
            }),
            MessageType::Planet => Some(IncomingMessage::Planet {
                name: payload
                    .get("planetName")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                start_x: payload.get("startX").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                start_y: payload.get("startY").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                orientation: direction_from_i32(
                    payload
                        .get("orientation")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32,
                ),
            }),
            MessageType::Done => Some(IncomingMessage::Done {
                message: payload
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
            }),
            _ => None,
        }
    }

    pub fn handle_incoming_message<M>(&mut self, msg: &IncomingMessage, p: &mut Pipeline<M>) {
        match msg {
            //state
            IncomingMessage::Path {
                start_x,
                start_y,
                start_direction,
                end_x,
                end_y,
                end_direction,
                status,
                weight,
            } => {
                println!(
                    "Path: {} {} {} {} {} {} {} {}",
                    start_x, start_y, start_direction, end_x, end_y, end_direction, status, weight
                );
                p.state.communication_status.receive_path = Some(MessagePathReceived {
                    start: ((*start_x, *start_y), direction_from_i32(*start_direction)),
                    end: ((*end_x, *end_y), direction_from_i32(*end_direction)),
                    weight: *weight,
                });

                p.state.movement_status = BotMovementStatus::MaybeScanningNode;
            }
            //state
            IncomingMessage::PathUnveiled {
                start_x,
                start_y,
                start_direction,
                end_x,
                end_y,
                end_direction,
                status,
                weight,
            } => {
                println!(
                    "PathUnveiled: {} {} {} {} {} {} {} {} {}",
                    start_x,
                    start_y,
                    start_direction,
                    end_x,
                    end_y,
                    end_y,
                    end_direction,
                    status,
                    weight
                );

                if let Some(slot) = p
                    .state
                    .communication_status
                    .receive_path_unveiled
                    .iter_mut()
                    .find(|s| s.is_none())
                {
                    *slot = Some(MessagePathReceived {
                        start: ((*start_x, *start_y), direction_from_i32(*start_direction)),
                        end: ((*end_x, *end_y), direction_from_i32(*end_direction)),
                        weight: *weight,
                    });
                } else {
                    println!("[Warning] receive_path_unveiled is full!");
                }
            }

            //state
            IncomingMessage::Target { x, y } => {
                println!("Target: {} {}", x, y);

                if let Some(slot) = p
                    .state
                    .communication_status
                    .receive_target_message
                    .iter_mut()
                    .find(|s| s.is_none())
                {
                    *slot = Some((*x, *y));
                } else {
                    println!("[Warning] receive_target_message is full!");
                }
            }

            //intent
            IncomingMessage::PathSelect { start_direction } => {
                println!("Path select: {}", start_direction);

                p.intent.direction.dominate(BusPriority::High);

                match start_direction {
                    0 => p.intent.direction.north.set(BusPriority::High, true),
                    90 => p.intent.direction.east.set(BusPriority::High, true),
                    180 => p.intent.direction.south.set(BusPriority::High, true),
                    270 => p.intent.direction.west.set(BusPriority::High, true),
                    _ => println!("[Warning] should not happen."),
                }

                p.state.communication_status.send_path_select = None;
                p.state.communication_status.receive_path_select = true;
            }

            //state
            IncomingMessage::Planet {
                name,
                start_x,
                start_y,
                orientation,
            } => {
                // println!("Planet: {} {} {} {:?}", name, start_x, start_y, orientation);
                let pname = name.as_bytes();
                p.state.init.name[..pname.len()].copy_from_slice(pname);
                p.state.init.start = ((*start_x, *start_y), *orientation);
                p.state.position = p.state.init.start;

                //subscribe to Planet
                if !p.state.communication_status.subscribe_planet {
                    println!("Subscribing to planet {}", name);
                    let _ = self.subscribe_planet(name);
                    p.state.communication_status.subscribe_planet = true;
                }
            }

            //state + intent
            IncomingMessage::Done { message } => {
                println!("Done: {}", message);
                p.state.communication_status.receive_done = true;
            }
        }
    }

    //pub fn send_telementry<N>(&mut self, p: Pipeline<N>) {}

    pub fn receive_and_handle<M>(&mut self, mut p: Pipeline<M>) -> Pipeline<(CommReceiveMessage, M)>
    where
        M: NotIn<CommReceiveMessage>,
    {
        if !p.state.communication_status.receive_message {
            return Pipeline::resolve(p);
        }

        let mut has_received = false;

        loop {
            if let Ok(Some(publish)) = self.receive_message(Duration::from_millis(7000)) {
                // println!("MQTT MESSAGE RECEIVED on topic: {}", publish.topic);

                match self.parse_message(&publish.topic, &publish.payload) {
                    Ok(Some(msg)) => {
                        // println!("Parsed message: {:?}", msg);

                        if let Some(incoming) = self.parse_incoming(&msg) {
                            has_received = true;
                            // println!("IncomingMessage created: {:?}", incoming);
                            self.handle_incoming_message(&incoming, &mut p);
                        } else {
                            // println!("Message could not be parsed into IncomingMessage");
                        }
                    }

                    Ok(None) => {
                        if p.state.communication_status.send_path_select.is_some() {
                            println!("No answere for PathSelect");
                            p.state.communication_status.send_path_select = None;
                            p.state.communication_status.receive_path_select = true;
                            break;
                        }
                    }

                    Err(_e) => {
                        // println!("Failed to parse MQTT message: {:?}", _e);
                    }
                }
            } else if has_received {
                break;
            }
        }

        p.state.communication_status.receive_message = false;
        Pipeline::resolve(p)
    }
}
