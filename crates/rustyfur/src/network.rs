use crate::{
    animation::{AnimationPlayer2D, Animator2D},
    components::{Collider2D, Sprite, Transform, Velocity},
    logic2d::{ObjectVariables2D, VariableTable2D},
};
use glam::{Vec2, Vec3};
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    time::Duration,
};

const MAX_MESSAGE: usize = 256 * 1024;
const MAX_PEERS: usize = 8;
mod auth;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NetworkMode {
    #[default]
    Local,
    Host,
    Client,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkManager2D {
    pub mode: NetworkMode,
    pub update_rate: f32,
}

impl Default for NetworkManager2D {
    fn default() -> Self {
        Self {
            mode: NetworkMode::Local,
            update_rate: 20.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkTransport2D {
    pub endpoint: String,
    pub authentication_env: String,
}

impl Default for NetworkTransport2D {
    fn default() -> Self {
        Self {
            endpoint: "127.0.0.1:47620".into(),
            authentication_env: String::new(),
        }
    }
}

pub struct LocalTransport2D;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkObject2D {
    pub id: String,
    pub spawn_on_clients: bool,
    pub replicate_variables: bool,
}

#[derive(Clone, Copy)]
pub struct ReplicateTransform2D;
#[derive(Clone, Copy)]
pub struct ReplicateAnimator2D;
#[derive(Clone, Copy)]
pub struct ReplicateBody2D;
pub(crate) struct RemoteAuthority2D;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnticipatedTransform2D {
    pub seconds: f32,
    pub smoothing: f32,
}

impl Default for AnticipatedTransform2D {
    fn default() -> Self {
        Self {
            seconds: 0.07,
            smoothing: 16.0,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Snapshot {
    objects: Vec<ObjectSnapshot>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ObjectSnapshot {
    id: String,
    transform: Option<Transform>,
    velocity: Option<Vec2>,
    clip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    spawn: Option<SpawnDescription>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    variables: Option<VariableTable2D>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SpawnDescription {
    sprite: Option<Sprite>,
    collider: Option<Collider2D>,
}

#[derive(Clone, Copy, PartialEq)]
struct Settings {
    mode: NetworkMode,
    endpoint: SocketAddr,
    rate: f32,
    authentication: Option<[u8; 32]>,
}

#[derive(Default)]
pub struct NetworkSession2D {
    settings: Option<Settings>,
    listener: Option<TcpListener>,
    peers: Vec<Peer>,
    connection: Option<Peer>,
    snapshots: HashMap<String, ObjectSnapshot>,
    spawned: HashMap<String, Entity>,
    elapsed: f32,
    retry: f32,
}

impl NetworkSession2D {
    pub fn stop(&mut self, world: &mut World) {
        if self.settings.is_some() {
            for entity in self.spawned.drain().map(|(_, entity)| entity) {
                let _ = world.despawn(entity);
            }
            let entities: Vec<_> = world
                .query::<&RemoteAuthority2D>()
                .iter()
                .map(|(entity, _)| entity)
                .collect();
            for entity in entities {
                let _ = world.remove_one::<RemoteAuthority2D>(entity);
            }
            *self = Self::default();
        }
    }

    pub fn update(&mut self, world: &mut World, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let next = settings(world);
        if next != self.settings {
            self.stop(world);
            self.settings = next;
        }
        let Some(settings) = self.settings else {
            return;
        };
        self.retry -= dt;
        if settings.mode == NetworkMode::Host {
            self.host(world, dt, settings);
        } else {
            self.client(world, dt, settings);
        }
    }

    fn host(&mut self, world: &World, dt: f32, settings: Settings) {
        if self.listener.is_none() && self.retry <= 0.0 {
            self.retry = 1.0;
            match TcpListener::bind(settings.endpoint).and_then(|listener| {
                listener.set_nonblocking(true)?;
                Ok(listener)
            }) {
                Ok(listener) => {
                    log::info!("Network server listening on {}", settings.endpoint);
                    self.listener = Some(listener);
                }
                Err(error) => log::warn!("Network host: {error}"),
            }
        }
        let Some(listener) = &self.listener else {
            return;
        };
        while self.peers.len() < MAX_PEERS {
            let Ok((stream, _)) = listener.accept() else {
                break;
            };
            if let Ok(peer) = Peer::new(stream, settings) {
                self.peers.push(peer);
            }
        }
        self.elapsed += dt;
        let sample = self.elapsed >= settings.rate.recip();
        let data = sample.then(|| capture(world)).flatten();
        if sample {
            self.elapsed = 0.0;
        }
        self.peers.retain_mut(|peer| {
            match peer.authenticate() {
                Ok(true) => {}
                Ok(false) => return true,
                Err(error) => {
                    log::debug!("Network peer: {error}");
                    return false;
                }
            }
            if let Some(data) = &data {
                if peer.written == peer.write.len() {
                    peer.write.clear();
                    if let Some(authentication) = &mut peer.authentication {
                        authentication.sign(&mut peer.write, &data[4..]);
                    } else {
                        peer.write.extend_from_slice(data);
                    }
                    peer.written = 0;
                }
            }
            peer.flush().is_ok()
        });
    }

    fn client(&mut self, world: &mut World, dt: f32, settings: Settings) {
        if self.connection.is_none() && self.retry <= 0.0 {
            self.retry = 1.0;
            match TcpStream::connect_timeout(&settings.endpoint, Duration::from_millis(75))
                .and_then(|stream| Peer::new(stream, settings))
            {
                Ok(peer) => {
                    log::info!("Connected to {}", settings.endpoint);
                    self.connection = Some(peer);
                }
                Err(error) => log::debug!("Network client: {error}"),
            }
        }
        if let Some(peer) = &mut self.connection {
            match peer.receive() {
                Ok(Some(snapshot)) => {
                    self.snapshots = snapshot
                        .objects
                        .into_iter()
                        .map(|object| (object.id.clone(), object))
                        .collect();
                }
                Ok(None) => {}
                Err(error) => {
                    log::warn!("Network connection closed: {error}");
                    self.connection = None;
                    self.snapshots.clear();
                }
            }
        }
        self.sync_spawned(world);
        apply(world, &self.snapshots, dt);
    }

    fn sync_spawned(&mut self, world: &mut World) {
        self.spawned.retain(|id, entity| {
            let keep = self
                .snapshots
                .get(id)
                .is_some_and(|object| object.spawn.is_some());
            if !keep {
                let _ = world.despawn(*entity);
            }
            keep && world.contains(*entity)
        });
        let local = object_ids(world);
        for (id, object) in &self.snapshots {
            if local.contains_key(id) {
                continue;
            }
            let (Some(spawn), Some(transform)) = (&object.spawn, object.transform) else {
                continue;
            };
            let entity = world.spawn((
                id.clone(),
                NetworkObject2D {
                    id: id.clone(),
                    replicate_variables: true,
                    ..Default::default()
                },
                transform,
                Velocity(Vec2::ZERO),
                ReplicateTransform2D,
                ReplicateBody2D,
                RemoteAuthority2D,
            ));
            if let Some(sprite) = spawn.sprite {
                let _ = world.insert_one(entity, sprite);
            }
            if let Some(collider) = spawn.collider {
                let _ = world.insert_one(entity, collider);
            }
            self.spawned.insert(id.clone(), entity);
        }
    }
}

fn settings(world: &World) -> Option<Settings> {
    if world.query::<&LocalTransport2D>().iter().next().is_some() {
        return None;
    }
    let manager = *world.query::<&NetworkManager2D>().iter().next()?.1;
    if manager.mode == NetworkMode::Local || !(1.0..=120.0).contains(&manager.update_rate) {
        return None;
    }
    let mut transport = world.query::<&NetworkTransport2D>();
    let (_, transport) = transport.iter().next()?;
    let endpoint = transport.endpoint.parse().ok()?;
    let authentication = if transport.authentication_env.is_empty() {
        None
    } else {
        let secret = std::env::var(&transport.authentication_env).ok()?;
        if secret.len() < 16 {
            return None;
        }
        Some(auth::key(&secret))
    };
    Some(Settings {
        mode: manager.mode,
        endpoint,
        rate: manager.update_rate,
        authentication,
    })
}

struct Peer {
    stream: TcpStream,
    read: Vec<u8>,
    write: Vec<u8>,
    written: usize,
    authentication: Option<auth::Authentication>,
}

impl Peer {
    fn new(stream: TcpStream, settings: Settings) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        stream.set_nodelay(true)?;
        Ok(Self {
            stream,
            read: Vec::new(),
            write: Vec::new(),
            written: 0,
            authentication: settings
                .authentication
                .map(|key| auth::Authentication::new(key, settings.mode))
                .transpose()?,
        })
    }

    fn authenticate(&mut self) -> io::Result<bool> {
        self.authentication
            .as_mut()
            .map_or(Ok(true), |authentication| {
                authentication.advance(&mut self.stream)
            })
    }

    fn flush(&mut self) -> io::Result<()> {
        while self.written < self.write.len() {
            match self.stream.write(&self.write[self.written..]) {
                Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero)),
                Ok(count) => self.written += count,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn receive(&mut self) -> io::Result<Option<Snapshot>> {
        if !self.authenticate()? {
            return Ok(None);
        }
        let mut latest = None;
        let mut bytes = [0; 8192];
        for _ in 0..48 {
            match self.stream.read(&mut bytes) {
                Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
                Ok(count) => self.read.extend_from_slice(&bytes[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
            let mut consumed = 0;
            while let Some(header) = self.read.get(consumed..consumed + 4) {
                let size = u32::from_le_bytes(header.try_into().unwrap()) as usize;
                let maximum_size = MAX_MESSAGE
                    + if self.authentication.is_some() {
                        auth::SIGNATURE_BYTES
                    } else {
                        0
                    };
                if size == 0 || size > maximum_size {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid scene snapshot size",
                    ));
                }
                let Some(bytes) = self.read.get(consumed + 4..consumed + 4 + size) else {
                    break;
                };
                let bytes = if let Some(authentication) = &mut self.authentication {
                    authentication.verify(bytes)?
                } else {
                    bytes
                };
                let snapshot = ron::de::from_bytes::<Snapshot>(bytes).map_err(io::Error::other)?;
                if snapshot.objects.len() > 4096
                    || !snapshot.objects.iter().all(ObjectSnapshot::valid)
                {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid scene snapshot",
                    ));
                }
                latest = Some(snapshot);
                consumed += size + 4;
            }
            if consumed > 0 {
                self.read.drain(..consumed);
            }
        }
        Ok(latest)
    }
}

impl ObjectSnapshot {
    fn valid(&self) -> bool {
        !self.id.is_empty()
            && self.id.len() <= 128
            && self.transform.is_none_or(|transform| {
                transform.position.is_finite()
                    && transform.position.abs().max_element() <= 100000.0
                    && transform.scale.is_finite()
                    && transform.scale.abs().max_element() <= 10000.0
                    && transform.rotation.is_finite()
                    && (transform.rotation.length_squared() - 1.0).abs() < 0.01
            })
            && self
                .velocity
                .is_none_or(|velocity| velocity.is_finite() && velocity.length_squared() < 1e10)
            && self.clip.as_ref().is_none_or(|clip| clip.len() <= 128)
            && self
                .spawn
                .as_ref()
                .is_none_or(|spawn| self.transform.is_some() && spawn.valid())
            && self.variables.as_ref().is_none_or(|variables| {
                variables.0.len() <= 128
                    && crate::logic2d::valid_table(variables)
                    && variables.0.keys().all(|name| name.len() <= 128)
            })
    }
}

impl SpawnDescription {
    fn valid(&self) -> bool {
        self.sprite.is_none_or(|sprite| {
            sprite.size.is_finite()
                && sprite.size.min_element() > 0.0
                && sprite.size.max_element() <= 10000.0
                && sprite.pivot.min_element() >= 0.0
                && sprite.pivot.max_element() <= 1.0
                && sprite
                    .tint
                    .iter()
                    .chain(&sprite.uv)
                    .all(|value| (0.0..=1.0).contains(value))
                && sprite
                    .nine_slice
                    .is_none_or(crate::components::SpriteSlice2D::valid)
        }) && self.collider.is_none_or(|collider| {
            collider.half_extents.is_finite()
                && collider.half_extents.min_element() > 0.0
                && collider.half_extents.max_element() <= 10000.0
        })
    }
}

fn object_ids(world: &World) -> HashMap<String, Option<Entity>> {
    let mut ids = HashMap::new();
    for (entity, (config, name)) in world.query::<(&NetworkObject2D, &String)>().iter() {
        let id = if config.id.is_empty() {
            name
        } else {
            &config.id
        };
        if !id.is_empty() && id.len() <= 128 {
            ids.entry(id.clone())
                .and_modify(|entry| *entry = None)
                .or_insert(Some(entity));
        }
    }
    ids
}

fn capture(world: &World) -> Option<Vec<u8>> {
    let mut objects = Vec::new();
    for (id, entity) in object_ids(world) {
        let Some(entity) = entity else {
            continue;
        };
        let Ok(config) = world.get::<&NetworkObject2D>(entity) else {
            continue;
        };
        let anticipated = world.get::<&AnticipatedTransform2D>(entity).is_ok();
        let has_transform = config.spawn_on_clients
            || anticipated
            || world.get::<&ReplicateTransform2D>(entity).is_ok();
        let transform = has_transform
            .then(|| {
                world
                    .get::<&Transform>(entity)
                    .ok()
                    .map(|transform| *transform)
            })
            .flatten();
        let has_body =
            config.spawn_on_clients || anticipated || world.get::<&ReplicateBody2D>(entity).is_ok();
        let velocity = has_body
            .then(|| {
                world
                    .get::<&Velocity>(entity)
                    .ok()
                    .map(|velocity| velocity.0)
            })
            .flatten();
        let clip = if world.get::<&ReplicateAnimator2D>(entity).is_ok() {
            world
                .get::<&AnimationPlayer2D>(entity)
                .ok()
                .and_then(|player| {
                    world
                        .get::<&Animator2D>(entity)
                        .ok()
                        .map(|animator| player.current_clip(&animator).to_owned())
                })
        } else {
            None
        };
        let update = ObjectSnapshot {
            id,
            transform,
            velocity,
            clip,
            spawn: config.spawn_on_clients.then(|| SpawnDescription {
                sprite: world.get::<&Sprite>(entity).ok().map(|sprite| *sprite),
                collider: world
                    .get::<&Collider2D>(entity)
                    .ok()
                    .map(|collider| *collider),
            }),
            variables: if config.replicate_variables {
                world
                    .get::<&ObjectVariables2D>(entity)
                    .ok()
                    .map(|variables| variables.0.clone())
            } else {
                None
            },
        };
        if update.valid() {
            objects.push(update);
        }
    }
    objects.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    let data = ron::to_string(&Snapshot { objects }).ok()?;
    if data.len() > MAX_MESSAGE {
        return None;
    }
    let mut bytes = (data.len() as u32).to_le_bytes().to_vec();
    bytes.extend_from_slice(data.as_bytes());
    Some(bytes)
}

fn apply(world: &mut World, snapshots: &HashMap<String, ObjectSnapshot>, dt: f32) {
    for (id, entity) in object_ids(world) {
        let Some(entity) = entity else {
            continue;
        };
        let Some(snapshot) = snapshots.get(&id) else {
            let _ = world.remove_one::<RemoteAuthority2D>(entity);
            continue;
        };
        let replicate_variables = world
            .get::<&NetworkObject2D>(entity)
            .is_ok_and(|config| config.replicate_variables);
        if replicate_variables {
            if let Some(variables) = &snapshot.variables {
                let _ = world.insert_one(entity, ObjectVariables2D(variables.clone()));
            }
        }
        let anticipate = world
            .get::<&AnticipatedTransform2D>(entity)
            .ok()
            .map(|config| *config);
        if anticipate.is_some() || world.get::<&ReplicateTransform2D>(entity).is_ok() {
            if let (Some(target), Ok(mut transform)) =
                (snapshot.transform, world.get::<&mut Transform>(entity))
            {
                let (offset, interpolation) = anticipate.map_or((Vec3::ZERO, 1.0), |config| {
                    (
                        snapshot.velocity.unwrap_or_default().extend(0.0) * config.seconds,
                        -(-dt * config.smoothing).exp_m1(),
                    )
                });
                transform.position = transform
                    .position
                    .lerp(target.position + offset, interpolation);
                transform.rotation = transform
                    .rotation
                    .slerp(target.rotation.normalize(), interpolation);
                transform.scale = transform.scale.lerp(target.scale, interpolation);
            }
        }
        if world.get::<&ReplicateBody2D>(entity).is_ok() {
            if let (Some(speed), Ok(mut velocity)) =
                (snapshot.velocity, world.get::<&mut Velocity>(entity))
            {
                velocity.0 = speed;
            }
        }
        if (snapshot.transform.is_some()
            && (anticipate.is_some() || world.get::<&ReplicateTransform2D>(entity).is_ok()))
            || (snapshot.velocity.is_some() && world.get::<&ReplicateBody2D>(entity).is_ok())
        {
            let _ = world.insert_one(entity, RemoteAuthority2D);
        }
        if world.get::<&ReplicateAnimator2D>(entity).is_ok() {
            if let Some(clip) = &snapshot.clip {
                let _ = crate::animation::play_clip(world, entity, clip, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{thread, time::Instant};

    #[test]
    fn localhost_replicates_transform_and_body_then_releases_client_authority() -> anyhow::Result<()>
    {
        let mut host_world = World::new();
        host_world.spawn((
            NetworkManager2D {
                mode: NetworkMode::Host,
                ..Default::default()
            },
            NetworkTransport2D {
                endpoint: "127.0.0.1:0".into(),
                ..Default::default()
            },
        ));
        let position = Vec3::new(4.0, -2.0, 1.0);
        let speed = Vec2::new(3.0, -1.0);
        host_world.spawn((
            String::from("Host Actor"),
            NetworkObject2D {
                id: "actor".into(),
                ..Default::default()
            },
            ReplicateTransform2D,
            ReplicateBody2D,
            Transform::at(position),
            Velocity(speed),
        ));
        let spawned = host_world.spawn((
            String::from("Host Spawned"),
            NetworkObject2D {
                id: "spawned".into(),
                spawn_on_clients: true,
                replicate_variables: true,
            },
            Transform::at(position),
            Sprite::solid(Vec2::ONE, [1.0; 4]),
            ObjectVariables2D(VariableTable2D(std::collections::BTreeMap::from([(
                "score".into(),
                4.0,
            )]))),
        ));
        let mut host = NetworkSession2D::default();
        host.update(&mut host_world, 0.05);
        let endpoint = host
            .listener
            .as_ref()
            .expect("Host is listening")
            .local_addr()?;

        let mut client_world = World::new();
        client_world.spawn((
            NetworkManager2D {
                mode: NetworkMode::Client,
                ..Default::default()
            },
            NetworkTransport2D {
                endpoint: endpoint.to_string(),
                ..Default::default()
            },
        ));
        let actor = client_world.spawn((
            String::from("Client Actor"),
            NetworkObject2D {
                id: "actor".into(),
                ..Default::default()
            },
            ReplicateTransform2D,
            ReplicateBody2D,
            Transform::default(),
            Velocity(Vec2::ZERO),
        ));
        let mut client = NetworkSession2D::default();
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline && client_world.get::<&RemoteAuthority2D>(actor).is_err() {
            host.update(&mut host_world, 0.05);
            client.update(&mut client_world, 0.05);
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(client_world.get::<&Transform>(actor)?.position, position);
        assert_eq!(client_world.get::<&Velocity>(actor)?.0, speed);
        assert!(client_world.get::<&RemoteAuthority2D>(actor).is_ok());
        let object = client.spawned["spawned"];
        assert_eq!(client_world.get::<&Transform>(object)?.position, position);
        assert_eq!(
            client_world.get::<&ObjectVariables2D>(object)?.0 .0["score"],
            4.0
        );
        host_world.despawn(spawned)?;
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline && client_world.contains(object) {
            host.update(&mut host_world, 0.05);
            client.update(&mut client_world, 0.05);
            thread::sleep(Duration::from_millis(5));
        }
        assert!(!client_world.contains(object));
        client.stop(&mut client_world);
        assert!(client_world.get::<&RemoteAuthority2D>(actor).is_err());
        assert!(client.connection.is_none());
        Ok(())
    }
}
