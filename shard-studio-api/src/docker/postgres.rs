use crate::docker::DockerContainer;
use bollard::plugin::{ContainerCreateBody, HostConfig, PortBinding};
use std::collections::HashMap;

/// The PostgreSQL image used for creating containers.
const POSTGRES_IMAGE: &str = "postgres:16-alpine";
/// The port on which PostgreSQL is exposed within the container.
const POSTGRES_PORT: u16 = 5432;
/// 1 CPU limit for each container in nanoseconds.
const NANO_CPUS: i64 = 1_000_000_000;
/// 1GB of memory limit for each container.
const MEMORY_BYTES: i64 = 1024 * 1024 * 1024;

/// PostgreSQL docker container information and configuration.
pub struct PostgresContainer {
    image: String,
    name: String,
    body: ContainerCreateBody,
    port: u16,
}

impl PostgresContainer {
    pub fn new(name: String) -> Self {
        let port = next_postgres_port();
        Self {
            image: POSTGRES_IMAGE.into(),
            name,
            body: postgres_create_container_body(port),
            port,
        }
    }

    /// Returns the host port bound to the container's PostgreSQL port.
    pub fn host_port(&self) -> u16 {
        self.port
    }
}

impl DockerContainer for PostgresContainer {
    fn image(&self) -> String {
        self.image.clone()
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn body(&self) -> ContainerCreateBody {
        self.body.clone()
    }
}

/// Creates the container body for a PostgreSQL container.
fn postgres_create_container_body(port: u16) -> ContainerCreateBody {
    let container_port = format!("{POSTGRES_PORT}/tcp");

    let port_bindings = HashMap::from([(
        container_port.clone(),
        Some(vec![PortBinding {
            host_ip: None,
            host_port: Some(port.to_string()),
        }]),
    )]);

    ContainerCreateBody {
        image: Some(POSTGRES_IMAGE.into()),
        env: Some(vec![
            "POSTGRES_USER=username".into(),
            "POSTGRES_PASSWORD=password".into(),
            "POSTGRES_DB=postgres".into(),
        ]),
        cmd: Some(vec![
            "postgres".into(),
            "-c".into(),
            "max_wal_size=4GB".into(),
            "-c".into(),
            "fsync=off".into(),
            "-c".into(),
            "full_page_writes=off".into(),
        ]),
        exposed_ports: Some(vec![container_port]),
        host_config: Some(HostConfig {
            port_bindings: Some(port_bindings),
            nano_cpus: Some(NANO_CPUS),
            memory: Some(MEMORY_BYTES),
            memory_swap: Some(MEMORY_BYTES),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Returns the next available port number starting from 5432.
fn next_postgres_port() -> u16 {
    use std::sync::atomic::{AtomicU16, Ordering};
    static PORT: AtomicU16 = AtomicU16::new(POSTGRES_PORT);
    PORT.fetch_add(1, Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_postgres_port_test() {
        let port = next_postgres_port();
        assert_eq!(port, POSTGRES_PORT);
        let port = next_postgres_port();
        assert_eq!(port, POSTGRES_PORT + 1);
    }

    #[test]
    fn container_body_exposes_the_given_host_port() {
        let body = postgres_create_container_body(6543);

        let bindings = body.host_config.unwrap().port_bindings.unwrap();
        let binding = bindings["5432/tcp"].as_ref().unwrap();
        assert_eq!(binding[0].host_port.as_deref(), Some("6543"));
        assert_eq!(body.image.as_deref(), Some(POSTGRES_IMAGE));
    }

    #[test]
    fn container_body_limits_cpu_and_memory_without_swap() {
        let host_config = postgres_create_container_body(6543).host_config.unwrap();
        assert_eq!(host_config.nano_cpus, Some(NANO_CPUS));
        assert_eq!(host_config.memory, Some(MEMORY_BYTES));
        assert_eq!(host_config.memory_swap, Some(MEMORY_BYTES));
    }
}
