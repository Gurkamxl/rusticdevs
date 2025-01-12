use libp2p::{gossipsub, NetworkBehaviour};

#[derive(NetworkBehaviour)]
pub struct ChatBehaviour {
    pub gossipsub: gossipsub::Behaviour,
}
