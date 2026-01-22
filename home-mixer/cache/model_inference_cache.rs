// 模型推理缓存
// 缓存Phoenix模型的推理结果

use super::{CacheError, MultiLevelCacheManager};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// 模型推理缓存
pub struct ModelInferenceCache {
    /// 多层缓存管理器
    cache_manager: Arc<MultiLevelCacheManager>,
}

/// 模型预测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPrediction {
    /// 用户ID
    pub user_id: u64,
    /// 候选ID列表
    pub candidate_ids: Vec<i64>,
    /// 预测分数
    pub scores: HashMap<i64, f32>,
    /// 创建时间戳
    pub created_at: u64,
}

impl ModelInferenceCache {
    /// 创建新的模型推理缓存
    pub fn new(cache_manager: Arc<MultiLevelCacheManager>) -> Self {
        Self { cache_manager }
    }
    
    /// 构建缓存键
    fn build_cache_key(user_id: u64, candidate_ids: &[i64]) -> String {
        let mut sorted_ids = candidate_ids.to_vec();
        sorted_ids.sort();
        let ids_str = sorted_ids.iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!("model_prediction:{}:{}", user_id, ids_str)
    }
    
    /// 获取缓存的预测
    pub async fn get_cached_prediction(
        &self,
        user_id: u64,
        candidate_ids: &[i64]
    ) -> Result<Option<ModelPrediction>, CacheError> {
        let cache_key = Self::build_cache_key(user_id, candidate_ids);
        self.cache_manager.get(&cache_key).await
    }
    
    /// 缓存预测结果
    pub async fn cache_prediction(
        &self,
        user_id: u64,
        candidate_ids: &[i64],
        scores: &HashMap<i64, f32>
    ) -> Result<(), CacheError> {
        let cache_key = Self::build_cache_key(user_id, candidate_ids);
        
        let prediction = ModelPrediction {
            user_id,
            candidate_ids: candidate_ids.to_vec(),
            scores: scores.clone(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("Failed to get system time")
                .as_secs(),
        };
        
        // 缓存1小时
        self.cache_manager.set(&cache_key, &prediction, Some(3600)).await
    }
    
    /// 批量获取缓存
    pub async fn batch_get_cached_predictions(
        &self,
        requests: &[(u64, Vec<i64>)]
    ) -> Result<Vec<Option<ModelPrediction>>, CacheError> {
        let mut results = Vec::new();
        
        for (user_id, candidate_ids) in requests {
            let result = self.get_cached_prediction(user_id, candidate_ids).await?;
            results.push(result);
        }
        
        Ok(results)
    }
    
    /// 批量缓存预测
    pub async fn batch_cache_predictions(
        &self,
        predictions: &[(u64, Vec<i64>, HashMap<i64, f32>)]
    ) -> Result<(), CacheError> {
        for (user_id, candidate_ids, scores) in predictions {
            self.cache_prediction(user_id, candidate_ids, scores).await?;
        }
        Ok(())
    }
    
    /// 失效用户的所有缓存
    pub async fn invalidate_user(&self, user_id: u64) -> Result<(), CacheError> {
        // 注意：这里需要遍历所有键来匹配用户ID
        // 在实际实现中，可以使用更高效的方法（如Redis的SCAN命令）
        // 这里简化实现，仅作为示例
        
        // 在实际系统中，应该使用前缀匹配删除
        // 例如：cache.delete("model_prediction:*") 或使用Redis的KEYS命令
        
        Ok(())
    }
    
    /// 获取缓存统计
    pub async fn stats(&self) -> CacheStatistics {
        CacheStatistics {
            l1_hit_rate: self.cache_manager.l1_hit_rate(),
            l2_hit_rate: self.cache_manager.l2_hit_rate().await.unwrap_or(0.0),
            l3_hit_rate: self.cache_manager.l3_hit_rate().await.unwrap_or(0.0),
            overall_hit_rate: self.cache_manager.overall_hit_rate().await,
        }
    }
}

/// 缓存统计信息
#[derive(Debug, Clone)]
pub struct CacheStatistics {
    /// L1缓存命中率
    pub l1_hit_rate: f64,
    /// L2缓存命中率
    pub l2_hit_rate: f64,
    /// L3缓存命中率
    pub l3_hit_rate: f64,
    /// 总体命中率
    pub overall_hit_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_model_inference_cache() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache_manager = Arc::new(
            MultiLevelCacheManager::new(super::super::CacheConfig::default())
                .with_l3_cache(temp_dir.path().to_str().unwrap())
                .expect("Failed to create cache")
        );
        
        let cache = ModelInferenceCache::new(cache_manager);
        
        let user_id = 12345u64;
        let candidate_ids = vec![1i64, 2, 3];
        let mut scores = HashMap::new();
        scores.insert(1, 0.9f32);
        scores.insert(2, 0.8f32);
        scores.insert(3, 0.7f32);
        
        // 缓存预测
        cache.cache_prediction(user_id, &candidate_ids, &scores)
            .await
            .expect("Failed to cache prediction");
        
        // 获取缓存
        let result = cache.get_cached_prediction(user_id, &candidate_ids)
            .await
            .expect("Failed to get cached prediction");
        
        assert!(result.is_some());
        let prediction = result.unwrap();
        assert_eq!(prediction.user_id, user_id);
        assert_eq!(prediction.scores, scores);
    }
}
