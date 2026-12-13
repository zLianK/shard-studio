/// Prefix used for all container names created by Shard Studio.
const CONTAINER_NAME_PREFIX: &str = "shard-studio";

/// Returns the name for the main container
pub fn container_name_main(distribution: &str) -> String {
    format!("{}{distribution}", main_name_prefix())
}

/// Returns the name for the container of the shard with the given index.
pub fn container_name_shard(index: usize) -> String {
    format!("{}{index}", shard_name_prefix())
}

/// Returns the prefixes of the names of the database containers. Other
/// containers, such as Grafana, share only the application prefix.
pub fn database_name_prefixes() -> [String; 2] {
    [main_name_prefix(), shard_name_prefix()]
}

/// Returns the prefix shared by the names of the main containers.
fn main_name_prefix() -> String {
    format!("{CONTAINER_NAME_PREFIX}-main-")
}

/// Returns the prefix shared by the names of the shard containers.
pub fn shard_name_prefix() -> String {
    format!("{CONTAINER_NAME_PREFIX}-shard-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_database_containers_match_the_database_prefixes() {
        let matches = |name: &str| {
            database_name_prefixes()
                .iter()
                .any(|prefix| name.starts_with(prefix))
        };

        assert!(matches(&container_name_main("uniform")));
        assert!(matches(&container_name_shard(0)));
        assert!(!matches("shard-studio-grafana"));
        assert!(!matches("shard-studio-nginx"));
    }

    #[test]
    fn container_names_are_distinct() {
        assert_eq!(container_name_main("uniform"), "shard-studio-main-uniform");
        assert_eq!(container_name_shard(3), "shard-studio-shard-3");
        assert_ne!(container_name_shard(0), container_name_shard(1));
        assert_ne!(
            container_name_main("uniform"),
            container_name_main("zipfian")
        );
        assert_ne!(container_name_main("uniform"), container_name_shard(0));
    }
}
