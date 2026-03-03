use rumqttc as mqtt;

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
}

/// Example error for flattening rumqttc errors.
pub enum EasyError {
    Connection(mqtt::ConnectionError),
    Recv(mqtt::RecvError),
    RecvTimeout(mqtt::RecvTimeoutError),
}
