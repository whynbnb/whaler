//! Live smoke tests against locally installed engines. They are ignored by default
//! because they require a running Docker or Podman daemon.
//!
//! Run with: `cargo test --test live_engines -- --ignored --nocapture`

use whaler::backend::audit::audit_containers;
use whaler::backend::engine;
use whaler::backend::models::{EngineKind, Profile};

fn print_snapshot(kind: EngineKind) {
    let profile = Profile::local(kind);
    let snap = engine::fetch_snapshot(&profile);
    println!(
        "[{}] connected={} version={} containers={} images={} volumes={} networks={} pods={} stats={} disk_rows={} errors={:?}",
        kind.display(),
        snap.info.connected,
        snap.info.version,
        snap.containers.len(),
        snap.images.len(),
        snap.volumes.len(),
        snap.networks.len(),
        snap.pods.len(),
        snap.stats.len(),
        snap.disk.len(),
        snap.errors
    );
    assert!(
        snap.info.connected,
        "{} engine not reachable",
        kind.display()
    );
    assert!(!snap.images.is_empty());
    assert!(!snap.networks.is_empty());

    let mut details = vec![];
    for c in snap.containers.iter().take(3) {
        match engine::inspect_container(&profile, &c.id, &c.ports) {
            Ok(d) => {
                println!(
                    "  container {} state={} user={} mounts={} networks={} env={} host.privileged={}",
                    d.name,
                    d.state,
                    d.user,
                    d.mounts.len(),
                    d.networks.len(),
                    d.env.len(),
                    d.host.privileged
                );
                details.push(d);
            }
            Err(e) => println!("  inspect {} failed: {e}", c.name),
        }
    }
    let report = audit_containers(&details);
    println!(
        "  audit score={} grade={} findings={} (H{} M{} L{})",
        report.score,
        report.grade,
        report.findings.len(),
        report.high,
        report.medium,
        report.low
    );
    for c in snap.containers.iter().take(3) {
        if let Ok(logs) = engine::container_logs(&profile, &c.id, 5) {
            println!("  logs {}: {} chars", c.name, logs.chars().count());
        }
    }
    if let Some(first_vol) = snap.volumes.first() {
        println!(
            "  volume {} created={} raw={}b",
            first_vol.name,
            first_vol.created,
            first_vol.raw.len()
        );
    }
    if let Some(first_net) = snap.networks.first() {
        println!(
            "  network {} subnet={} gateway={} containers={:?}",
            first_net.name, first_net.subnet, first_net.gateway, first_net.containers
        );
    }
    if let Some(first_pod) = snap.pods.first() {
        println!(
            "  pod {} status={} containers={}",
            first_pod.name,
            first_pod.status,
            first_pod.containers.len()
        );
    }
}

#[test]
#[ignore]
fn docker_live_snapshot() {
    print_snapshot(EngineKind::Docker);
}

#[test]
#[ignore]
fn podman_live_snapshot() {
    print_snapshot(EngineKind::Podman);
}

#[test]
#[ignore]
fn podman_pod_create_and_remove() {
    let profile = Profile::local(EngineKind::Podman);
    let name = format!("whaler-pod-test-{}", chrono::Utc::now().timestamp());
    let created = engine::create_pod(&profile, &name, &["127.0.0.1:18999:80".to_string()], "");
    println!("create_pod: {created:?}");
    assert!(created.is_ok());
    let pods = engine::list_pods(&profile).unwrap();
    let pod = pods
        .iter()
        .find(|p| p.name == name)
        .expect("created pod listed");
    println!(
        "pod listed: {} {} containers={}",
        pod.id,
        pod.status,
        pod.containers.len()
    );
    let removed = engine::remove_pod(&profile, &name, true);
    println!("remove_pod: {removed:?}");
    assert!(removed.is_ok());
}
