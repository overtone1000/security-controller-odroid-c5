use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub enum Command
{
    
}

#[cfg(test)]
mod tests {

    use super::*;

    fn check_serialization(command: &Command) {
        println!("Serialization test:");
        let serialized = serde_json::to_string(command).expect("Should serialize.");
        println!("   {}", serialized);
        let deserialized: Command = serde_json::from_str(&serialized).expect("Should deserialize.");
        println!("   {:?}", deserialized);
        assert_eq!(*command,deserialized)        
    }

    #[test]
    fn serialization() {
        
    }
}