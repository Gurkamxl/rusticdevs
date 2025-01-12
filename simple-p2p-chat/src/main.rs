use libp2p::futures::StreamExt;
use libp2p::{
    core::upgrade,
    gossipsub::{self, Behaviour as Gossipsub, MessageAuthenticity, IdentTopic, ValidationMode},
    identity, noise,
    swarm::{self, SwarmEvent},
    tcp, Transport,
    PeerId, Swarm, Multiaddr,
};
use std::error::Error;
use std::time::Duration;
use tokio::sync::mpsc;
use warp::Filter;

#[derive(libp2p::swarm::NetworkBehaviour)]
struct ChatBehaviour {
    gossipsub: Gossipsub,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();

    // Parse command-line arguments
    let args: Vec<String> = std::env::args().collect();
    let web_port = args.get(1).map(|s| s.parse().unwrap_or(3030)).unwrap_or(3030);
    let dial_addr = args.get(2).cloned();

    // Create a random PeerId
    let id_keys = identity::Keypair::generate_ed25519();
    let peer_id = PeerId::from(id_keys.public());
    println!("Local peer id: {peer_id}");

    // Set up noise keys
    let noise_config = noise::Config::new(&id_keys).expect("noise config");

    // Set up transport
    let transport = tcp::tokio::Transport::new(tcp::Config::default())
        .upgrade(upgrade::Version::V1)
        .authenticate(noise_config)
        .multiplex(libp2p::yamux::Config::default())
        .boxed();

    // Create a Gossipsub topic
    let topic = IdentTopic::new("chat");

    // Set up swarm with modified gossipsub config
    let mut swarm = {
        // Modified gossipsub configuration for minimal peer requirements
        let gossipsub_config = gossipsub::ConfigBuilder::default()
            .heartbeat_interval(Duration::from_secs(1))
            .validation_mode(ValidationMode::Anonymous) // Changed to anonymous
            .mesh_n_low(0)             // Allow empty mesh
            .mesh_n(1)                 // Need only one peer
            .mesh_outbound_min(0)      // No outbound minimum
            .mesh_n_high(2)            // Maximum of 2 peers
            .gossip_lazy(1)            // Reduce gossip
            .history_length(5)         // Reduce history size
            .history_gossip(1)         // Reduce gossip history
            .flood_publish(true)       // Enable flood publishing
            .build()
            .expect("Valid config");

        let mut gossipsub = gossipsub::Behaviour::new(
            MessageAuthenticity::Anonymous, // Changed to anonymous
            gossipsub_config,
        ).expect("Valid configuration");

        // Add explicit support for default protocol
        gossipsub.add_explicit_peer(&peer_id);

        let behaviour = ChatBehaviour { gossipsub };

        Swarm::new(
            transport,
            behaviour,
            peer_id,
            swarm::Config::with_tokio_executor(),
        )
    };

    // Subscribe to the topic
    swarm.behaviour_mut().gossipsub.subscribe(&topic).unwrap();

    // Listen on all interfaces and random port
    swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

    // Create a channel for sending messages
    let (tx, mut rx) = mpsc::channel(32);

    // Create the web server routes
    let routes = warp::path!("send" / String)
        .map(move |message: String| {
            let _ = tx.try_send(message);
            warp::reply::json(&"Message sent")
        });

    // Start the web server
    tokio::spawn(warp::serve(routes).run(([0, 0, 0, 0], web_port)));

    println!("Web server running on port {}", web_port);
    println!("To send a message, open a web browser and visit:");
    println!("http://YOUR_IP:{}/send/YourMessage", web_port);

    // Dial another peer if specified
    if let Some(addr) = dial_addr {
        let multiaddr: Multiaddr = addr.parse()?;
        swarm.dial(multiaddr)?;
        println!("Dialed {}", addr);
    }

    // Event loop
    loop {
        tokio::select! {
            Some(message) = rx.recv() => {
                if !message.is_empty() {
                    println!("Publishing message: {}", message);
                    match swarm.behaviour_mut().gossipsub
                        .publish(topic.clone(), message.as_bytes()) {
                            Ok(_) => println!("Message published successfully"),
                            Err(gossipsub::PublishError::InsufficientPeers) => (),
                            Err(e) => println!("Publish error: {e:?}"),
                    }
                }
            }
            event = swarm.select_next_some() => {
                match event {
                    SwarmEvent::Behaviour(event) => {
                        if let ChatBehaviourEvent::Gossipsub(gossipsub::Event::Message { 
                            message_id,
                            propagation_source,
                            message,
                        }) = event {
                            println!(
                                "Got message: '{}' with id: {} from peer: {}",
                                String::from_utf8_lossy(&message.data),
                                message_id,
                                propagation_source
                            );
                        }
                    }
                    SwarmEvent::NewListenAddr { address, .. } => {
                        println!("Listening on {}", address);
                    }
                    SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                        println!("Connected to peer: {}", peer_id);
                    }
                    _ => {}
                }
            }
        }
    }
}
