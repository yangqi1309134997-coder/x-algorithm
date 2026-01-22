// 告警管理器
// 管理告警规则和通知机制

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// 告警级别
#[derive(Debug, Clone, PartialEq)]
pub enum AlertLevel {
    Info,
    Warning,
    Critical,
    Emergency,
}

/// 告警类型
#[derive(Debug, Clone)]
pub enum AlertType {
    /// QPS异常
    QPSAnomaly,
    /// 延迟异常
    LatencyAnomaly,
    /// 错误率异常
    ErrorRateAnomaly,
    /// 缓存命中率异常
    CacheHitRateAnomaly,
    /// 系统资源异常
    SystemResourceAnomaly,
}

/// 告警规则
#[derive(Debug, Clone)]
pub struct AlertRule {
    /// 规则名称
    pub name: String,
    /// 告警类型
    pub alert_type: AlertType,
    /// 告警级别
    pub level: AlertLevel,
    /// 阈值
    pub threshold: f64,
    /// 比较操作
    pub comparison: Comparison,
    /// 触发持续时间（秒）
    pub duration_seconds: u64,
    /// 是否启用
    pub enabled: bool,
}

/// 比较操作
#[derive(Debug, Clone)]
pub enum Comparison {
    GreaterThan,
    LessThan,
    Equal,
}

/// 告警状态
#[derive(Debug, Clone)]
pub enum AlertStatus {
    /// 正常
    Normal,
    /// 触发中
    Triggered,
    /// 已发送
    Sent,
    /// 已恢复
    Recovered,
}

/// 告警信息
#[derive(Debug, Clone)]
pub struct Alert {
    /// 告警ID
    pub id: String,
    /// 规则名称
    pub rule_name: String,
    /// 告警类型
    pub alert_type: AlertType,
    /// 告警级别
    pub level: AlertLevel,
    /// 触发时间
    pub triggered_at: u64,
    /// 当前值
    pub current_value: f64,
    /// 阈值
    pub threshold: f64,
    /// 状态
    pub status: AlertStatus,
    /// 消息
    pub message: String,
}

/// 告警通知器trait
pub trait AlertNotifier: Send + Sync {
    /// 发送告警
    async fn send_alert(&self, alert: &Alert) -> Result<(), String>;
}

/// 告警管理器
pub struct AlertManager {
    /// 告警规则
    rules: Vec<AlertRule>,
    /// 活跃告警
    active_alerts: Arc<RwLock<HashMap<String, Alert>>>,
    /// 通知器
    notifiers: Vec<Arc<dyn AlertNotifier>>,
}

impl AlertManager {
    /// 创建新的告警管理器
    pub fn new(notifiers: Vec<Arc<dyn AlertNotifier>>) -> Self {
        Self {
            rules: Vec::new(),
            active_alerts: Arc::new(RwLock::new(HashMap::new())),
            notifiers,
        }
    }
    
    /// 添加告警规则
    pub fn add_rule(&mut self, rule: AlertRule) {
        self.rules.push(rule);
    }
    
    /// 检查指标并触发告警
    pub async fn check_and_trigger_alerts(
        &self,
        metrics: &HashMap<String, f64>
    ) -> Result<Vec<Alert>, String> {
        let mut triggered_alerts = Vec::new();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("Failed to get system time")
            .as_secs();
        
        for rule in &self.rules {
            if !rule.enabled {
                continue;
            }
            
            if let Some(current_value) = metrics.get(&rule.name) {
                let should_trigger = match rule.comparison {
                    Comparison::GreaterThan => *current_value > rule.threshold,
                    Comparison::LessThan => *current_value < rule.threshold,
                    Comparison::Equal => (*current_value - rule.threshold).abs() < 0.01,
                };
                
                if should_trigger {
                    let mut active_alerts = self.active_alerts.write().await;
                    
                    // 检查是否已有活跃告警
                    if let Some(existing_alert) = active_alerts.get(&rule.name) {
                        // 更新现有告警
                        let alert = Alert {
                            id: existing_alert.id.clone(),
                            rule_name: rule.name.clone(),
                            alert_type: rule.alert_type.clone(),
                            level: rule.level.clone(),
                            triggered_at: now,
                            current_value: *current_value,
                            threshold: rule.threshold,
                            status: AlertStatus::Triggered,
                            message: format!(
                                "{}: Current value {:.2} exceeds threshold {:.2}",
                                rule.name, current_value, rule.threshold
                            ),
                        };
                        active_alerts.insert(rule.name.clone(), alert);
                    } else {
                        // 创建新告警
                        let alert = Alert {
                            id: format!("{}-{}", rule.name, now),
                            rule_name: rule.name.clone(),
                            alert_type: rule.alert_type.clone(),
                            level: rule.level.clone(),
                            triggered_at: now,
                            current_value: *current_value,
                            threshold: rule.threshold,
                            status: AlertStatus::Triggered,
                            message: format!(
                                "{}: Current value {:.2} exceeds threshold {:.2}",
                                rule.name, current_value, rule.threshold
                            ),
                        };
                        active_alerts.insert(rule.name.clone(), alert);
                        
                        // 发送通知
                        for notifier in &self.notifiers {
                            if let Err(e) = notifier.send_alert(&alert).await {
                                return Err(format!("Failed to send alert: {}", e));
                            }
                        }
                    }
                    
                    triggered_alerts.push(alert);
                } else {
                    // 检查告警是否应该恢复
                    if let Some(existing_alert) = active_alerts.get(&rule.name) {
                        let should_recover = match rule.comparison {
                            Comparison::GreaterThan => *current_value <= rule.threshold,
                            Comparison::LessThan => *current_value >= rule.threshold,
                            Comparison::Equal => (*current_value - rule.threshold).abs() >= 0.01,
                        };
                        
                        if should_recover {
                            let alert = Alert {
                                id: existing_alert.id.clone(),
                                rule_name: rule.name.clone(),
                                alert_type: rule.alert_type.clone(),
                                level: rule.level.clone(),
                                triggered_at: now,
                                current_value: *current_value,
                                threshold: rule.threshold,
                                status: AlertStatus::Recovered,
                                message: format!(
                                    "{}: Recovered. Current value {:.2} is back to normal",
                                    rule.name, current_value
                                ),
                            };
                            
                            active_alerts.insert(rule.name.clone(), alert);
                            
                            // 发送恢复通知
                            for notifier in &self.notifiers {
                                let _ = notifier.send_alert(&alert).await;
                            }
                        }
                    }
                }
            }
        }
        
        Ok(triggered_alerts)
    }
    
    /// 获取活跃告警
    pub async fn get_active_alerts(&self) -> Vec<Alert> {
        let active_alerts = self.active_alerts.read().await;
        active_alerts.values().cloned().collect()
    }
    
    /// 清除活跃告警
    pub async fn clear_alerts(&self) {
        let mut active_alerts = self.active_alerts.write().await;
        active_alerts.clear();
    }
}

/// 默认告警规则
pub fn default_alert_rules() -> Vec<AlertRule> {
    vec![
        AlertRule {
            name: "high_qps".to_string(),
            alert_type: AlertType::QPSAnomaly,
            level: AlertLevel::Warning,
            threshold: 1000.0,
            comparison: Comparison::GreaterThan,
            duration_seconds: 60,
            enabled: true,
        },
        AlertRule {
            name: "high_latency".to_string(),
            alert_type: AlertType::LatencyAnomaly,
            level: AlertLevel::Warning,
            threshold: 200.0,
            comparison: Comparison::GreaterThan,
            duration_seconds: 60,
            enabled: true,
        },
        AlertRule {
            name: "high_error_rate".to_string(),
            alert_type: AlertType::ErrorRateAnomaly,
            level: AlertLevel::Critical,
            threshold: 0.05,
            comparison: Comparison::GreaterThan,
            duration_seconds: 60,
            enabled: true,
        },
        AlertRule {
            name: "low_cache_hit_rate".to_string(),
            alert_type: AlertType::CacheHitRateAnomaly,
            level: AlertLevel::Warning,
            threshold: 0.5,
            comparison: Comparison::LessThan,
            duration_seconds: 300,
            enabled: true,
        },
        AlertRule {
            name: "high_cpu_usage".to_string(),
            alert_type: AlertType::SystemResourceAnomaly,
            level: AlertLevel::Critical,
            threshold: 0.8,
            comparison: Comparison::GreaterThan,
            duration_seconds: 60,
            enabled: true,
        },
        AlertRule {
            name: "high_memory_usage".to_string(),
            alert_type: AlertType::SystemResourceAnomaly,
            level: AlertLevel::Critical,
            threshold: 0.8,
            comparison: Comparison::GreaterThan,
            duration_seconds: 60,
            enabled: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_alert_manager_basic() {
        let manager = AlertManager::new(Vec::new());
        
        // 添加测试规则
        manager.add_rule(AlertRule {
            name: "test_alert".to_string(),
            alert_type: AlertType::QPSAnomaly,
            level: AlertLevel::Warning,
            threshold: 100.0,
            comparison: Comparison::GreaterThan,
            duration_seconds: 60,
            enabled: true,
        });
        
        // 测试正常值
        let mut metrics = HashMap::new();
        metrics.insert("test_alert".to_string(), 50.0f64);
        
        let alerts = manager.check_and_trigger_alerts(&metrics).await
            .expect("Failed to check alerts");
        
        assert_eq!(alerts.len(), 0);
        
        // 测试触发告警
        metrics.insert("test_alert".to_string(), 150.0f64);
        
        let alerts = manager.check_and_trigger_alerts(&metrics).await
            .expect("Failed to check alerts");
        
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].level, AlertLevel::Warning);
        
        // 测试恢复
        metrics.insert("test_alert".to_string(), 80.0f64);
        
        let alerts = manager.check_and_trigger_alerts(&metrics).await
            .expect("Failed to check alerts");
        
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].status, AlertStatus::Recovered);
    }
}
