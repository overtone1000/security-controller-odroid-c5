use tokio::sync::{mpsc::{self, UnboundedReceiver}, watch};

use crate::comm::{frontend::Command, internal::InternalServiceNotification};

pub(crate) mod frontend;
pub(crate) mod internal;

pub struct CommunicationHub
{
    frontend_command_receiver:mpsc::UnboundedReceiver<Command>,
    internal_notification_receiver:mpsc::UnboundedReceiver<InternalServiceNotification>, //Cannot clone, instead, make a new receiver by subscribing to the sender
    spoke:CommunicationSpoke
}

#[derive(Clone)]
pub struct CommunicationSpoke
{
    frontend_command_sender:mpsc::UnboundedSender<Command>,
    internal_notification_sender:mpsc::UnboundedSender<InternalServiceNotification>    
}

impl CommunicationHub
{
    pub fn new()->CommunicationHub
    {
        let (
            internal_notification_sender,
            internal_notification_receiver
        ) = mpsc::unbounded_channel::<InternalServiceNotification>();
        
        //receiver doesn't implement clone so can't pass it in to a service.
        let (
            frontend_command_sender,
            frontend_command_receiver
        ) = tokio::sync::mpsc::unbounded_channel::<Command>();


        let spoke = CommunicationSpoke {
            frontend_command_sender,
            internal_notification_sender
        };

        CommunicationHub{
            frontend_command_receiver,
            internal_notification_receiver,
            spoke
        }
    }   

    pub fn spoke(&self)->&CommunicationSpoke
    {
        &self.spoke
    }
}

impl CommunicationSpoke
{
    
}