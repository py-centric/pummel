use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Algorithm used to distribute virtual users across worker nodes.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ShardStrategy {
    WeightedCapacity,
    RoundRobin,
}

/// Runtime health and execution state of a distributed worker node.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WorkerStatus {
    Ready,
    Running,
    Degraded,
    Offline,
}

/// Registered distributed load-generator worker node and telemetry snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkerNode {
    pub id: String,
    pub hostname: String,
    pub region: String,
    pub endpoint: String,
    pub cpu_cores: u32,
    pub capacity_weight: u32,
    pub assigned_vus: usize,
    pub active_vus: usize,
    pub current_rps: f64,
    pub avg_latency_ms: f64,
    pub error_rate_pct: f64,
    pub cpu_usage_pct: f64,
    pub memory_mb: f64,
    pub last_heartbeat_ms: u64,
    pub status: WorkerStatus,
}

/// Periodic heartbeat telemetry payload submitted by a worker node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerHeartbeat {
    pub active_vus: usize,
    pub current_rps: f64,
    pub avg_latency_ms: f64,
    pub error_rate_pct: f64,
    pub cpu_usage_pct: f64,
    pub memory_mb: f64,
    pub status: Option<WorkerStatus>,
}

/// Threshold settings for horizontal worker cluster autoscaling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoScaleConfig {
    pub enabled: bool,
    pub min_workers: usize,
    pub max_workers: usize,
    pub scale_up_cpu_pct: f64,
    pub scale_down_cpu_pct: f64,
    pub scale_up_p95_ms: f64,
    pub cooldown_sec: u64,
}

impl Default for AutoScaleConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            min_workers: 1,
            max_workers: 12,
            scale_up_cpu_pct: 75.0,
            scale_down_cpu_pct: 25.0,
            scale_up_p95_ms: 450.0,
            cooldown_sec: 15,
        }
    }
}

/// Scaling recommendation emitted by [`ClusterCoordinator`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ScaleAction {
    Hold,
    ScaleUp,
    ScaleDown,
}

/// Autoscaling decision including target worker count and rationale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoScaleDecision {
    pub action: ScaleAction,
    pub reason: String,
    pub target_worker_count: usize,
}

/// Distributed cluster coordinator managing worker quorum, sharding, and autoscaling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterCoordinator {
    pub quorum_workers: usize,
    pub shard_strategy: ShardStrategy,
    pub workers: Vec<WorkerNode>,
    pub auto_scale: AutoScaleConfig,
    pub last_scale_epoch_sec: u64,
}

impl Default for ClusterCoordinator {
    fn default() -> Self {
        Self {
            quorum_workers: 1,
            shard_strategy: ShardStrategy::WeightedCapacity,
            workers: vec![WorkerNode {
                id: "local-worker-1".to_string(),
                hostname: "127.0.0.1".to_string(),
                region: "local".to_string(),
                endpoint: "http://127.0.0.1:8001".to_string(),
                cpu_cores: std::thread::available_parallelism()
                    .map(|n| n.get() as u32)
                    .unwrap_or(4),
                capacity_weight: 100,
                assigned_vus: 0,
                active_vus: 0,
                current_rps: 0.0,
                avg_latency_ms: 0.0,
                error_rate_pct: 0.0,
                cpu_usage_pct: 0.0,
                memory_mb: 0.0,
                last_heartbeat_ms: 0,
                status: WorkerStatus::Ready,
            }],
            auto_scale: AutoScaleConfig::default(),
            last_scale_epoch_sec: 0,
        }
    }
}

impl ClusterCoordinator {
    /// Registers a new worker node and returns its assigned ID.
    pub fn register_worker(
        &mut self,
        hostname: String,
        region: String,
        endpoint: String,
        cpu_cores: u32,
        capacity_weight: u32,
    ) -> WorkerNode {
        let id = format!("worker-{}", &Uuid::new_v4().to_string()[..8]);
        let node = WorkerNode {
            id,
            hostname,
            region,
            endpoint,
            cpu_cores: cpu_cores.max(1),
            capacity_weight: capacity_weight.max(1),
            assigned_vus: 0,
            active_vus: 0,
            current_rps: 0.0,
            avg_latency_ms: 0.0,
            error_rate_pct: 0.0,
            cpu_usage_pct: 0.0,
            memory_mb: 0.0,
            last_heartbeat_ms: 0,
            status: WorkerStatus::Ready,
        };
        self.workers.push(node.clone());
        node
    }

    /// Removes a worker node by ID.
    pub fn remove_worker(&mut self, id: &str) -> bool {
        let before = self.workers.len();
        self.workers.retain(|w| w.id != id);
        self.workers.len() < before
    }

    /// Updates telemetry and status from a worker heartbeat.
    pub fn record_heartbeat(&mut self, id: &str, hb: WorkerHeartbeat, now_ms: u64) -> bool {
        if let Some(worker) = self.workers.iter_mut().find(|w| w.id == id) {
            worker.active_vus = hb.active_vus;
            worker.current_rps = hb.current_rps;
            worker.avg_latency_ms = hb.avg_latency_ms;
            worker.error_rate_pct = hb.error_rate_pct;
            worker.cpu_usage_pct = hb.cpu_usage_pct;
            worker.memory_mb = hb.memory_mb;
            worker.last_heartbeat_ms = now_ms;
            if let Some(status) = hb.status {
                worker.status = status;
            } else if worker.cpu_usage_pct >= 92.0 || worker.error_rate_pct >= 15.0 {
                worker.status = WorkerStatus::Degraded;
            } else if worker.active_vus > 0 {
                worker.status = WorkerStatus::Running;
            } else {
                worker.status = WorkerStatus::Ready;
            }
            true
        } else {
            false
        }
    }

    /// Counts workers that are not offline.
    #[must_use]
    pub fn online_worker_count(&self) -> usize {
        self.workers
            .iter()
            .filter(|w| w.status != WorkerStatus::Offline)
            .count()
    }

    /// Returns true if online workers satisfy the configured quorum.
    #[must_use]
    pub fn quorum_satisfied(&self) -> bool {
        self.online_worker_count() >= self.quorum_workers
    }

    /// Distributes `total_concurrency` VUs across all non-offline workers using `shard_strategy`.
    pub fn distribute_vus(&mut self, total_concurrency: usize) {
        let online_indices: Vec<usize> = self
            .workers
            .iter()
            .enumerate()
            .filter_map(|(i, w)| (w.status != WorkerStatus::Offline).then_some(i))
            .collect();

        for w in &mut self.workers {
            w.assigned_vus = 0;
        }
        if online_indices.is_empty() || total_concurrency == 0 {
            return;
        }

        match self.shard_strategy {
            ShardStrategy::RoundRobin => {
                let base = total_concurrency / online_indices.len();
                let mut rem = total_concurrency % online_indices.len();
                for idx in online_indices {
                    let extra = usize::from(rem > 0);
                    rem = rem.saturating_sub(1);
                    self.workers[idx].assigned_vus = base + extra;
                }
            }
            ShardStrategy::WeightedCapacity => {
                let total_weight: u64 = online_indices
                    .iter()
                    .map(|&i| u64::from(self.workers[i].capacity_weight.max(1)))
                    .sum();
                let mut assigned_sum = 0usize;
                let mut remainders: Vec<(usize, f64)> = Vec::with_capacity(online_indices.len());

                for &idx in &online_indices {
                    let exact = (total_concurrency as f64
                        * f64::from(self.workers[idx].capacity_weight.max(1)))
                        / (total_weight as f64);
                    let floored = exact.floor() as usize;
                    self.workers[idx].assigned_vus = floored;
                    assigned_sum += floored;
                    remainders.push((idx, exact - (floored as f64)));
                }

                let mut rem = total_concurrency.saturating_sub(assigned_sum);
                remainders.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (idx, _) in remainders {
                    if rem == 0 {
                        break;
                    }
                    self.workers[idx].assigned_vus += 1;
                    rem -= 1;
                }
            }
        }
    }

    /// Evaluates whether the cluster should scale up, scale down, or hold.
    #[must_use]
    pub fn evaluate_auto_scale(
        &self,
        current_p95_ms: f64,
        now_epoch_sec: u64,
    ) -> AutoScaleDecision {
        let online = self.online_worker_count();
        if !self.auto_scale.enabled {
            return AutoScaleDecision {
                action: ScaleAction::Hold,
                reason: "Auto-scaling disabled".to_string(),
                target_worker_count: online,
            };
        }
        if now_epoch_sec.saturating_sub(self.last_scale_epoch_sec) < self.auto_scale.cooldown_sec {
            return AutoScaleDecision {
                action: ScaleAction::Hold,
                reason: "Within auto-scale cooldown window".to_string(),
                target_worker_count: online,
            };
        }

        let online_workers: Vec<&WorkerNode> = self
            .workers
            .iter()
            .filter(|w| w.status != WorkerStatus::Offline)
            .collect();
        let avg_cpu = if online_workers.is_empty() {
            0.0
        } else {
            online_workers.iter().map(|w| w.cpu_usage_pct).sum::<f64>()
                / (online_workers.len() as f64)
        };

        if (avg_cpu >= self.auto_scale.scale_up_cpu_pct
            || current_p95_ms >= self.auto_scale.scale_up_p95_ms)
            && online < self.auto_scale.max_workers
        {
            return AutoScaleDecision {
                action: ScaleAction::ScaleUp,
                reason: format!(
                    "Pressure detected (avg CPU {avg_cpu:.1}%, p95 {current_p95_ms:.1}ms)"
                ),
                target_worker_count: (online + 1).min(self.auto_scale.max_workers),
            };
        }

        if avg_cpu <= self.auto_scale.scale_down_cpu_pct && online > self.auto_scale.min_workers {
            return AutoScaleDecision {
                action: ScaleAction::ScaleDown,
                reason: format!("Low utilization (avg CPU {avg_cpu:.1}%)"),
                target_worker_count: online.saturating_sub(1).max(self.auto_scale.min_workers),
            };
        }

        AutoScaleDecision {
            action: ScaleAction::Hold,
            reason: format!("Balanced (avg CPU {avg_cpu:.1}%, p95 {current_p95_ms:.1}ms)"),
            target_worker_count: online,
        }
    }

    /// Aggregates per-region health metrics.
    #[must_use]
    pub fn region_summary(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        for w in &self.workers {
            if w.status != WorkerStatus::Offline {
                *counts.entry(w.region.clone()).or_insert(0) += 1;
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weighted_vu_distribution_exact_sum() {
        let mut coord = ClusterCoordinator::default();
        coord.workers[0].capacity_weight = 100;
        coord.register_worker(
            "worker-2".into(),
            "eu-west-1".into(),
            "http://127.0.0.1:8002".into(),
            8,
            200,
        );
        coord.distribute_vus(100);
        let total: usize = coord.workers.iter().map(|w| w.assigned_vus).sum();
        assert_eq!(total, 100);
        assert_eq!(coord.workers[0].assigned_vus, 33);
        assert_eq!(coord.workers[1].assigned_vus, 67);
    }

    #[test]
    fn test_round_robin_skips_offline() {
        let mut coord = ClusterCoordinator {
            shard_strategy: ShardStrategy::RoundRobin,
            ..ClusterCoordinator::default()
        };
        let w2 = coord.register_worker(
            "worker-2".into(),
            "us-east-1".into(),
            "http://127.0.0.1:8002".into(),
            4,
            100,
        );
        let _ = coord.record_heartbeat(
            &w2.id,
            WorkerHeartbeat {
                active_vus: 0,
                current_rps: 0.0,
                avg_latency_ms: 0.0,
                error_rate_pct: 0.0,
                cpu_usage_pct: 0.0,
                memory_mb: 0.0,
                status: Some(WorkerStatus::Offline),
            },
            1000,
        );
        coord.distribute_vus(50);
        assert_eq!(coord.workers[0].assigned_vus, 50);
        assert_eq!(coord.workers[1].assigned_vus, 0);
    }

    #[test]
    fn test_auto_scale_decisions() {
        let mut coord = ClusterCoordinator::default();
        coord.auto_scale.enabled = true;
        coord.auto_scale.cooldown_sec = 10;
        coord.workers[0].cpu_usage_pct = 85.0;

        let d = coord.evaluate_auto_scale(120.0, 20);
        assert_eq!(d.action, ScaleAction::ScaleUp);
        assert_eq!(d.target_worker_count, 2);
    }
}
