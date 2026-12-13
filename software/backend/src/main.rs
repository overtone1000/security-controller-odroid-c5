use std::time::Duration;

use devices::{Pin, odroid_c5::{ODROID_C5_GPIO_DEVICE_NAME, pins}};
use security_controller_backend::{comm::CommunicationHub, mqtt::{self, MQTTConfiguration}};
use tokio::time::sleep;
use tokio_gpiod::{Chip, Options};

//Use pull up line for sensors (6).
//Guess use pull down for motion sensor (1).
//Use pull down line for siren (1).

const SIREN_PIN:Pin=pins::GPIOH5;

const MOTION_PIN:Pin=pins::GPIODV1;

const SENSOR0:Pin=pins::GPIOX0;
const SENSOR1:Pin=pins::GPIOX1;
const SENSOR2:Pin=pins::GPIOX2;
const SENSOR3:Pin=pins::GPIOX3;
const SENSOR4:Pin=pins::GPIOD2_SCL1;
const SENSOR5:Pin=pins::GPIOD3_SDA1;

#[tokio::main]
async fn main() {

    let hub=CommunicationHub::new();
    let spoke=hub.spoke();
    
    //let line_numbers = ODROID_C5_GPIO.map(|pin|{pin.gpio_line});
    
    const OUTPUT_LINE_NUMBERS:[u32;1] = [SIREN_PIN.gpio_line];

    let input_future=tokio::spawn(
        async {
            const INPUT_LINE_NUMBERS:[u32;7] = [       
                MOTION_PIN.gpio_line,
                SENSOR0.gpio_line,
                SENSOR1.gpio_line,
                SENSOR2.gpio_line,
                SENSOR3.gpio_line,
                SENSOR4.gpio_line,
                SENSOR5.gpio_line,
            ];

            match Chip::new(ODROID_C5_GPIO_DEVICE_NAME).await // open chip
            {
                Ok(chip)=>{
                    let input_options = Options::input(INPUT_LINE_NUMBERS)
                    .edge(tokio_gpiod::EdgeDetect::Both)
                    .consumer("my-inputs");
                    
                    
                        match chip.request_lines(input_options).await
                        {
                            Ok(inputs)=>{
                                loop {
                                    println!("Hello, world! {:?}", std::time::SystemTime::now());
                                    match inputs.get_values([false; INPUT_LINE_NUMBERS.len()]).await
                                    {
                                        Ok(values)=>{
                                            eprintln!("Values: {:?}",values);
                                        },
                                        Err(e)=>{eprintln!("Get values error: {:?}",e);}        
                                    }
                                    sleep(Duration::from_secs(5)).await
                                }
                            },
                            Err(e)=>{eprintln!("Request lines error: {:?}",e);}
                        }
                },
                Err(e)=>{eprintln!("New chip error: {:?}",e);}
            }
        }
    );

    let mqtt_client_future = {
        let spokeclone=spoke.clone();
        
        eprintln!("Need to make MQTT configuration configurable by the frontend.");
        eprintln!("Need to restart this service when configuration is changed.");
        let mqtt_config=MQTTConfiguration
        { 
            id: todo!(),
            name: todo!(),
            origin_name: todo!(),
            origin_sw: todo!(),
            client_id: todo!(),
            server_url: todo!(),
            server_port: todo!(), 
            object_id: todo!(),
            discovery_prefix: todo!() 
        };

        tokio::spawn(
            async move {
                loop {
                    println!("MQTT client starting.");
                    let client = mqtt::get_has_client(&spokeclone, &mqtt_config).await;
                    match client.run().await
                    {
                        Ok(_) => {
                            println!("MQTT client ended gracefully. Restarting immediately.")
                        },
                        Err(e) => {
                            eprintln!("MQTT client error: {:?}. Restarting immediately.",e)
                        },
                    }
                }
            }
        )
        //tokio::spawn(async move{
        //        let mqtt_client=mqtt::get_has_client(spokeclone, paramsclone.mqtt_config, paramsclone.kiosk_uid).await;
        //        mqtt_client.run().await
        //    }
        //)
    };
}