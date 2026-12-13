use std::{collections::HashMap, sync::Arc};

use has_mqtt::{component::HomeAssistantDeviceComponent, device::HomeAssistantDeviceConfiguration, mqtt_client::{DEFAULT_DISCOVERY_PREFIX, HASMQTTClient}, platform::{binary_sensor::component::BinarySensor, switch::{component::Switch, state::SwitchState}, text::component::Text}};
use hyper_util::server::conn::auto;
use tokio::sync::{broadcast, mpsc::UnboundedSender};

use crate::comm::CommunicationSpoke;

#[derive(Debug, Clone)]
pub struct MQTTConfiguration
{
    pub id:String,
    pub name:String,
    pub origin_name:String,
    pub origin_sw:String,
    pub client_id:String,
    pub server_url:String,
    pub server_port:u16,
    pub object_id:String,
    pub discovery_prefix:String
}

pub async fn get_has_client(spoke:&CommunicationSpoke, config:&MQTTConfiguration)->HASMQTTClient
{
    let mut cmps_hm:HashMap<String,HomeAssistantDeviceComponent> = HashMap::new();

    let mut add_cmp = |name:String,component:HomeAssistantDeviceComponent|->(){
        cmps_hm.insert(name,component);
    };

    let device_id="security_controller";
    let device_name="Security Controller";

    add_cmp(
    "Binary_Sensor_1".to_string(),
        BinarySensor::new(
            device_id,
            device_name,
            "binary_sensor_1",
            "Binary Sensor 1"
        )
    );

    add_cmp(
    "Binary_Sensor_2".to_string(),
        BinarySensor::new(
            device_id,
            device_name,
            "binary_sensor_2",
            "Binary Sensor 2"
        )
    );

    add_cmp(
    "Binary_Sensor_3".to_string(),
        BinarySensor::new(
            device_id,
            device_name,
            "binary_sensor_3",
            "Binary Sensor 3"
        )
    );

    add_cmp(
    "Binary_Sensor_4".to_string(),
        BinarySensor::new(
            device_id,
            device_name,
            "binary_sensor_4",
            "Binary Sensor 4"
        )
    );

    add_cmp(
    "Binary_Sensor_5".to_string(),
        BinarySensor::new(
            device_id,
            device_name,
            "binary_sensor_5",
            "Binary Sensor 5"
        )
    );

    add_cmp(
    "Binary_Sensor_6".to_string(),
        BinarySensor::new(
            device_id,
            device_name,
            "binary_sensor_6",
            "Binary Sensor 6"
        )
    );

    add_cmp(
    "Motion_Sensor".to_string(),
        BinarySensor::new(
            device_id,
            device_name,
            "motion_sensor",
            "Motion Sensor"
        )
    );

    {
        let handle_state_change=|state|->Option<SwitchState>{
            eprintln!("NOT IMPLEMENTED YET!");
            Some(state)
        };

        add_cmp(
        "Siren_Switch".to_string(),
            Switch::new(
                device_id,
                device_name,
                "siren",
                "Siren",
                Some(Arc::new(handle_state_change))
            )
        );
    }

    let device=HomeAssistantDeviceConfiguration::new(
        config.id.to_string(),
        config.name.to_string(),
        config.origin_name.to_string(),
        config.origin_sw.to_string(),
        cmps_hm
    );


    let client = HASMQTTClient::start(
        &config.client_id,
        &config.server_url,
        config.server_port,
        &config.discovery_prefix,
        &config.object_id,
        device
    ).await;

    client
}