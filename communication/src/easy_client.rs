use std::time::Duration;

use rumqttc as mqtt;
use rumqttc::*;

/// An example implementation for an mqtt client.
/// Feel free to use this or write your own based off of this.
pub struct EasyMqttClient {
    pub client: mqtt::Client,
    pub connection: mqtt::Connection,
}

impl EasyMqttClient {
    pub fn new(broker: &str, port: u16, username: &str, password: &str, group_id: &str) -> Self {
        let client_id = String::from(group_id) + &uuid::Uuid::now_v7().to_string();

        let mut opts = mqtt::MqttOptions::new(client_id, broker, port);
        opts.set_transport(mqtt::Transport::tls_with_default_config())
            .set_clean_session(true)
            .set_keep_alive(std::time::Duration::from_secs(60))
            .set_credentials(username, password);

        let (client, connection) = mqtt::Client::new(opts, 1 << 12);
        Self { client, connection }
    }

    pub fn receive_message(
        &mut self,
        timeout: std::time::Duration,
    ) -> Result<Option<mqtt::Publish>, EasyError> {
        use mqtt::{Event, Incoming, Outgoing};
        use tracing::*;

        let received_data = self
            .connection
            .recv_timeout(timeout)
            .map_err(EasyError::RecvTimeout)?;
        let event = received_data.map_err(EasyError::Connection)?;

        match event {
            Event::Incoming(Incoming::Publish(mqtt_msg)) => {
                trace!("<raw {mqtt_msg:?}");

                return Ok(Some(mqtt_msg));
            }
            // ignore pings
            Event::Outgoing(Outgoing::PingReq | Outgoing::PingResp)
            | Event::Incoming(Incoming::PingReq | Incoming::PingResp) => {
                return Ok(None);
            }
            // log everything else
            event => trace!("rumqttc: received event: {:?}", event),
            // ignore all else
            // _ => {}
        }

        Ok(None)
    }

    /// Adds a Subscribe to the EventLoop and iterates over it until the Subscribe is sent
    /// Panics if it finds any unhandled Message, Subscribe, or Publish Events
    pub fn subscribe(&mut self, topic: &str) -> Result<(), EasyError> {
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

    /// Adds a Publish to the EventLoop and iterates over it until the Publish is sent
    /// Panics if it finds any unhandled Message, Subscribe, or Publish Events
    pub fn publish(&mut self, topic: &str, payload: Vec<u8>) -> Result<(), EasyError> {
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

/// Example error for flattening rumqttc errors.
/// Feel free to use this, extend it or write your own based off of this.
#[derive(Debug)]
pub enum EasyError {
    Client(mqtt::ClientError),
    Connection(mqtt::ConnectionError),
    Recv(mqtt::RecvError),
    RecvTimeout(mqtt::RecvTimeoutError),
}

impl core::fmt::Display for EasyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl core::error::Error for EasyError {}
