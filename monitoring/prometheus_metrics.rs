// Prometheus指标采集
// 采集系统性能指标并暴露给Prometheus

use prometheus::{Counter, Gauge, Histogram, Registry, TextEncoder, Encoder};
use std::sync::Arc;
use std::time::Instant;

/// Prometheus指标管理器
pub struct PrometheusMetrics {
    /// 注册表
    registry: Registry,
    
    /// QPS指标
    qps: Counter,
    /// 请求总数
    total_requests: Counter,
    /// 请求延迟（毫秒）
    request_latency: Histogram,
    /// 错误总数
    total_errors: Counter,
    /// 缓存命中数
    cache_hits: Counter,
    /// 缓存未命中数
    cache_misses: Counter,
    /// L1缓存命中率
    l1_cache_hit_rate: Gauge,
    /// L2缓存命中率
    l2_cache_hit_rate: Gauge,
    /// L3缓存命中率
    l3_cache_hit_rate: Gauge,
    /// 批次大小
    batch_size: Gauge,
    /// CPU使用率
    cpu_usage: Gauge,
    /// 内存使用率
    memory_usage: Gauge,
}

impl PrometheusMetrics {
    /// 创建新的Prometheus指标管理器
    pub fn new() -> Self {
        let registry = Registry::new();
        
        // 创建指标
        let qps = Counter::new(
            "requests_per_second",
            "Total number of requests per second"
        ).expect("Failed to create QPS counter");
        registry.register(Box::new(qps.clone())).expect("Failed to register QPS");
        
        let total_requests = Counter::new(
            "total_requests",
            "Total number of requests"
        ).expect("Failed to create total requests counter");
        registry.register(Box::new(total_requests.clone())).expect("Failed to register total requests");
        
        let request_latency = Histogram::with_opts(
            Histogram::opts("request_latency_ms", "Request latency in milliseconds"),
            vec![0.1, 0.5, 1.0, 2.5, 5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0, 5000.0, 10000.0]
        ).expect("Failed to create request latency histogram");
        registry.register(Box::new(request_latency.clone())).expect("Failed to register request latency");
        
        let total_errors = Counter::new(
            "total_errors",
            "Total number of errors"
        ).expect("Failed to create total errors counter");
        registry.register(Box::new(total_errors.clone())).expect("Failed to register total errors");
        
        let cache_hits = Counter::new(
            "cache_hits",
            "Total number of cache hits"
        ).expect("Failed to create cache hits counter");
        registry.register(Box::new(cache_hits.clone())).expect("Failed to register cache hits");
        
        let cache_misses = Counter::new(
            "cache_misses",
            "Total number of cache misses"
        ).expect("Failed to create cache misses counter");
        registry.register(Box::new(cache_misses.clone())).expect("Failed to register cache misses");
        
        let l1_cache_hit_rate = Gauge::new(
            "l1_cache_hit_rate",
            "L1 cache hit rate"
        ).expect("Failed to create L1 cache hit rate gauge");
        registry.register(Box::new(l1_cache_hit_rate.clone())).expect("Failed to register L1 cache hit rate");
        
        let l2_cache_hit_rate = Gauge::new(
            "l2_cache_hit_rate",
            "L2 cache hit rate"
        ).expect("Failed to create L2 cache hit rate gauge");
        registry.register(Box::new(l2_cache_hit_rate.clone())).expect("Failed to register L2 cache hit rate");
        
        let l3_cache_hit_rate = Gauge::new(
            "l3_cache_hit_rate",
            "L3 cache hit rate"
        ).expect("Failed to create L3 cache hit rate gauge");
        registry.register(Box::new(l3_cache_hit_rate.clone())).expect("Failed to register L3 cache hit rate");
        
        let batch_size = Gauge::new(
            "batch_size",
            "Current batch size"
        ).expect("Failed to create batch size gauge");
        registry.register(Box::new(batch_size.clone())).expect("Failed to register batch size");
        
        let cpu_usage = Gauge::new(
            "cpu_usage",
            "CPU usage percentage"
        ).expect("Failed to create CPU usage gauge");
        registry.register(Box::new(cpu_usage.clone())).expect("Failed to register CPU usage");
        
        let memory_usage = Gauge::new(
            "memory_usage",
            "Memory usage percentage"
        ).expect("Failed to create memory usage gauge");
        registry.register(Box::new(memory_usage.clone())).expect("Failed to register memory usage");
        
        Self {
            registry,
            qps,
            total_requests,
            request_latency,
            total_errors,
            cache_hits,
            cache_misses,
            l1_cache_hit_rate,
            l2_cache_hit_rate,
            l3_cache_hit_rate,
            batch_size,
            cpu_usage,
            memory_usage,
        }
    }
    
    /// 记录请求
    pub fn record_request(&self, latency_ms: u64) {
        self.total_requests.inc();
        self.request_latency.observe(latency_ms as f64);
    }
    
    /// 记录错误
    pub fn record_error(&self) {
        self.total_errors.inc();
    }
    
    /// 记录缓存命中
    pub fn record_cache_hit(&self) {
        self.cache_hits.inc();
    }
    
    /// 记录缓存未命中
    pub fn record_cache_miss(&self) {
        self.cache_misses.inc();
    }
    
    /// 更新缓存命中率
    pub fn update_cache_hit_rate(&self, level: usize, hit_rate: f64) {
        match level {
            1 => self.l1_cache_hit_rate.set(hit_rate),
            2 => self.l2_cache_hit_rate.set(hit_rate),
            3 => self.l3_cache_hit_rate.set(hit_rate),
            _ => {}
        }
    }
    
    /// 更新批次大小
    pub fn update_batch_size(&self, size: usize) {
        self.batch_size.set(size as f64);
    }
    
    /// 更新系统资源使用
    pub fn update_system_resources(&self, cpu: f64, memory: f64) {
        self.cpu_usage.set(cpu);
        self.memory_usage.set(memory);
    }
    
    /// 计算QPS
    pub fn calculate_qps(&self, duration_secs: u64) -> f64 {
        let count = self.total_requests.get() as u64;
        if duration_secs == 0 {
            return 0.0;
        }
        count as f64 / duration_secs as f64
    }
    
    /// 获取所有指标的Prometheus格式
    pub fn gather(&self) -> String {
        let encoder = TextEncoder::new();
        let metric_families = self.registry.gather();
        encoder.encode(&metric_families).expect("Failed to encode metrics")
    }
}

/// 请求计时器
pub struct RequestTimer {
    metrics: Arc<PrometheusMetrics>,
    start: Instant,
}

impl RequestTimer {
    /// 创建新的计时器
    pub fn new(metrics: Arc<PrometheusMetrics>) -> Self {
        Self {
            metrics,
            start: Instant::now(),
        }
    }
    
    /// 完成计时并记录
    pub fn finish(self) {
        let duration = self.start.elapsed();
        let latency_ms = duration.as_millis();
        self.metrics.record_request(latency_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_prometheus_metrics_creation() {
        let metrics = PrometheusMetrics::new();
        
        // 验证指标创建成功
        assert_eq!(metrics.total_requests.get(), 0);
        assert_eq!(metrics.total_errors.get(), 0);
    }
    
    #[test]
    fn test_request_timer() {
        let metrics = Arc::new(PrometheusMetrics::new());
        let timer = RequestTimer::new(metrics);
        
        timer.finish();
        
        // 验证请求被记录
        assert_eq!(metrics.total_requests.get(), 1);
    }
}
