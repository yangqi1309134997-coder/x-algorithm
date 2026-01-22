// 多层缓存策略模块
// 包含L1/L2/L3三级缓存实现和动态批次管理

pub mod dynamic_batch;
pub mod l1_cache;
pub mod l2_cache;
pub mod l3_cache;
pub mod multi_level_cache;
pub mod model_inference_cache;
pub mod user_feature_cache;
pub mod candidate_score_cache;

pub use dynamic_batch::{DynamicBatchManager, DynamicBatchConfig, BatchStatistics};
pub use l1_cache::InMemoryCache;
pub use l2_cache::RedisCache;
pub use l3_cache::DiskCache;
pub use multi_level_cache::MultiLevelCacheManager;
pub use model_inference_cache::ModelInferenceCache;
pub use user_feature_cache::UserFeatureCache;
pub use candidate_score_cache::CandidateScoreCache;

use serde::{Deserialize, Serialize};

/// 缓存配置
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// L1缓存最大大小
    pub l1_max_size: usize,
    /// L1缓存TTL（秒）
    pub l1_ttl_seconds: u64,
    /// L2缓存最大大小
    pub l2_max_size: usize,
    /// L2缓存TTL（秒）
    pub l2_ttl_seconds: u64,
    /// L3缓存最大大小
    pub l3_max_size: usize,
    /// L3缓存TTL（秒）
    pub l3_ttl_seconds: u64,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            l1_max_size: 10000,
            l1_ttl_seconds: 300,      // 5分钟
            l2_max_size: 100000,
            l2_ttl_seconds: 3600,     // 1小时
            l3_max_size: 1000000,
            l3_ttl_seconds: 86400,    // 24小时
        }
    }
}

/// 缓存值包装器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheValue {
    /// 实际值
    pub value: Vec<u8>,
    /// 创建时间戳
    pub created_at: u64,
    /// TTL（秒）
    pub ttl: u64,
}

impl CacheValue {
    /// 创建新的缓存值
    pub fn new(value: Vec<u8>, ttl: u64) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("Failed to get system time")
            .as_secs();
        
        Self {
            value,
            created_at: now,
            ttl,
        }
    }
    
    /// 检查缓存是否过期
    pub fn is_expired(&self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("Failed to get system time")
            .as_secs();
        
        now > self.created_at + self.ttl
    }
}

/// 缓存错误类型
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    #[error("Cache miss: key '{0}' not found")]
    Miss(String),
    
    #[error("Cache expired: key '{0}'")]
    Expired(String),
    
    #[error("Serialization error: {0}")]
    Serialization(String),
    
    #[error("Deserialization error: {0}")]
    Deserialization(String),
    
    #[error("Redis error: {0}")]
    Redis(String),
    
    #[error("IO error: {0}")]
    Io(String),
    
    #[error("Other error: {0}")]
    Other(String),
}
