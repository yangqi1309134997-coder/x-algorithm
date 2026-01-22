// 动态批次管理器
// 基于系统负载动态调整批次大小

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// 动态批次配置
#[derive(Debug, Clone)]
pub struct DynamicBatchConfig {
    /// 最小批次大小
    pub min_batch_size: usize,
    /// 最大批次大小
    pub max_batch_size: usize,
    /// 目标延迟（毫秒）
    pub target_latency_ms: u64,
    /// 延迟容忍度（毫秒）
    pub latency_tolerance_ms: u64,
    /// 调整因子（0-1）
    pub adjustment_factor: f64,
    /// 延迟历史记录数量
    pub latency_history_size: usize,
}

impl Default for DynamicBatchConfig {
    fn default() -> Self {
        Self {
            min_batch_size: 1,
            max_batch_size: 128,
            target_latency_ms: 100,
            latency_tolerance_ms: 50,
            adjustment_factor: 0.1,
            latency_history_size: 100,
        }
    }
}

/// 动态批次管理器
pub struct DynamicBatchManager {
    /// 配置
    config: DynamicBatchConfig,
    /// 当前批次大小
    current_batch_size: usize,
    /// 延迟历史
    latency_history: VecDeque<u64>,
    /// CPU使用率历史
    cpu_history: VecDeque<f64>,
    /// 内存使用率历史
    memory_history: VecDeque<f64>,
}

impl DynamicBatchManager {
    /// 创建新的动态批次管理器
    pub fn new(config: DynamicBatchConfig) -> Self {
        let initial_batch_size = (config.min_batch_size + config.max_batch_size) / 2;
        
        Self {
            config,
            current_batch_size: initial_batch_size,
            latency_history: VecDeque::with_capacity(config.latency_history_size),
            cpu_history: VecDeque::with_capacity(config.latency_history_size),
            memory_history: VecDeque::with_capacity(config.latency_history_size),
        }
    }
    
    /// 获取当前批次大小
    pub fn current_batch_size(&self) -> usize {
        self.current_batch_size
    }
    
    /// 记录延迟并调整批次大小
    pub fn record_latency_and_adjust(&mut self, latency_ms: u64) {
        // 记录延迟
        self.latency_history.push_back(latency_ms);
        if self.latency_history.len() > self.config.latency_history_size {
            self.latency_history.pop_front();
        }
        
        // 计算平均延迟
        let avg_latency = self.calculate_avg_latency();
        
        // 调整批次大小
        self.adjust_batch_size(avg_latency);
    }
    
    /// 记录系统资源使用
    pub fn record_system_metrics(&mut self, cpu_usage: f64, memory_usage: f64) {
        self.cpu_history.push_back(cpu_usage);
        if self.cpu_history.len() > self.config.latency_history_size {
            self.cpu_history.pop_front();
        }
        
        self.memory_history.push_back(memory_usage);
        if self.memory_history.len() > self.config.latency_history_size {
            self.memory_history.pop_front();
        }
    }
    
    /// 计算平均延迟
    fn calculate_avg_latency(&self) -> u64 {
        if self.latency_history.is_empty() {
            return 0;
        }
        
        let sum: u64 = self.latency_history.iter().sum();
        sum / self.latency_history.len() as u64
    }
    
    /// 调整批次大小
    fn adjust_batch_size(&mut self, avg_latency: u64) {
        let target_latency = self.config.target_latency_ms;
        let tolerance = self.config.latency_tolerance_ms;
        let adjustment_factor = self.config.adjustment_factor;
        
        // 如果延迟超过目标+容忍度，减小批次
        if avg_latency > target_latency + tolerance {
            let decrease_ratio = (avg_latency - target_latency) as f64 / target_latency as f64;
            let new_size = (self.current_batch_size as f64 * (1.0 - adjustment_factor * decrease_ratio.min(1.0))).ceil() as usize;
            self.current_batch_size = new_size.max(self.config.min_batch_size);
        }
        // 如果延迟低于目标-容忍度，增加批次
        else if avg_latency < target_latency.saturating_sub(tolerance) {
            let increase_ratio = (target_latency - avg_latency) as f64 / target_latency as f64;
            let new_size = (self.current_batch_size as f64 * (1.0 + adjustment_factor * increase_ratio.min(1.0))).ceil() as usize;
            self.current_batch_size = new_size.min(self.config.max_batch_size);
        }
    }
    
    /// 基于系统负载调整批次大小
    pub fn adjust_based_on_system_load(&mut self) {
        if self.cpu_history.is_empty() || self.memory_history.is_empty() {
            return;
        }
        
        let avg_cpu = self.calculate_average(&self.cpu_history);
        let avg_memory = self.calculate_average(&self.memory_history);
        
        // 如果CPU或内存使用率过高，减小批次
        if avg_cpu > 0.8 || avg_memory > 0.8 {
            let new_size = (self.current_batch_size as f64 * 0.8).ceil() as usize;
            self.current_batch_size = new_size.max(self.config.min_batch_size);
        }
        // 如果系统负载低，可以增加批次
        else if avg_cpu < 0.5 && avg_memory < 0.5 {
            let new_size = (self.current_batch_size as f64 * 1.1).ceil() as usize;
            self.current_batch_size = new_size.min(self.config.max_batch_size);
        }
    }
    
    /// 计算平均值
    fn calculate_average(&self, values: &VecDeque<f64>) -> f64 {
        if values.is_empty() {
            return 0.0;
        }
        
        let sum: f64 = values.iter().sum();
        sum / values.len() as f64
    }
    
    /// 获取统计信息
    pub fn statistics(&self) -> BatchStatistics {
        BatchStatistics {
            current_batch_size: self.current_batch_size,
            avg_latency_ms: self.calculate_avg_latency(),
            avg_cpu_usage: self.calculate_average(&self.cpu_history),
            avg_memory_usage: self.calculate_average(&self.memory_history),
            total_requests_processed: self.latency_history.len(),
        }
    }
}

/// 批次统计信息
#[derive(Debug, Clone)]
pub struct BatchStatistics {
    /// 当前批次大小
    pub current_batch_size: usize,
    /// 平均延迟（毫秒）
    pub avg_latency_ms: u64,
    /// 平均CPU使用率
    pub avg_cpu_usage: f64,
    /// 平均内存使用率
    pub avg_memory_usage: f64,
    /// 总处理请求数
    pub total_requests_processed: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dynamic_batch_adjustment() {
        let config = DynamicBatchConfig::default();
        let mut manager = DynamicBatchManager::new(config);
        
        // 初始批次大小应该在中间
        assert_eq!(manager.current_batch_size(), 64);
        
        // 模拟高延迟，应该减小批次
        manager.record_latency_and_adjust(200);
        assert!(manager.current_batch_size() < 64);
        
        // 模拟低延迟，应该增加批次
        manager.record_latency_and_adjust(50);
        assert!(manager.current_batch_size() > manager.current_batch_size());
    }
    
    #[test]
    fn test_system_load_adjustment() {
        let config = DynamicBatchConfig::default();
        let mut manager = DynamicBatchManager::new(config);
        
        // 记录高CPU使用率
        manager.record_system_metrics(0.9, 0.7);
        manager.adjust_based_on_system_load();
        
        // 批次应该减小
        assert!(manager.current_batch_size() < 64);
        
        // 记录低CPU使用率
        manager.record_system_metrics(0.3, 0.4);
        manager.adjust_based_on_system_load();
        
        // 批次应该增加
        assert!(manager.current_batch_size() > manager.current_batch_size());
    }
    
    #[test]
    fn test_batch_size_bounds() {
        let config = DynamicBatchConfig {
            min_batch_size: 10,
            max_batch_size: 100,
            ..Default::default()
        };
        let mut manager = DynamicBatchManager::new(config);
        
        // 模拟极端高延迟
        for _ in 0..20 {
            manager.record_latency_and_adjust(1000);
        }
        
        // 批次不应该低于最小值
        assert!(manager.current_batch_size() >= 10);
        
        // 模拟极端低延迟
        for _ in 0..20 {
            manager.record_latency_and_adjust(10);
        }
        
        // 批次不应该超过最大值
        assert!(manager.current_batch_size() <= 100);
    }
}
