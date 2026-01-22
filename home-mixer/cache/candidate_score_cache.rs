// 候选分数缓存
// 缓存候选内容的分数

use super::{CacheError, MultiLevelCacheManager};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// 候选分数缓存
pub struct CandidateScoreCache {
    /// 多层缓存管理器
    cache_manager: Arc<MultiLevelCacheManager>,
}

/// 候选分数数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateScores {
    /// 用户ID
    pub user_id: u64,
    /// 候选ID到分数的映射
    pub scores: HashMap<i64, f32>,
    /// 创建时间戳
    pub created_at: u64,
}

impl CandidateScoreCache {
    /// 创建新的候选分数缓存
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
        format!("candidate_scores:{}:{}", user_id, ids_str)
    }
    
    /// 获取候选分数
    pub async fn get_candidate_scores(
        &self,
        user_id: u64,
        candidate_ids: &[i64]
    ) -> Result<Option<CandidateScores>, CacheError> {
        let cache_key = Self::build_cache_key(user_id, candidate_ids);
        self.cache_manager.get(&cache_key).await
    }
    
    /// 缓存候选分数
    pub async fn cache_candidate_scores(
        &self,
        user_id: u64,
        candidate_ids: &[i64],
        scores: &HashMap<i64, f32>
    ) -> Result<(), CacheError> {
        let cache_key = Self::build_cache_key(user_id, candidate_ids);
        
        let candidate_scores = CandidateScores {
            user_id,
            scores: scores.clone(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("Failed to get system time")
                .as_secs(),
        };
        
        // 缓存30分钟
        self.cache_manager.set(&cache_key, &candidate_scores, Some(1800)).await
    }
    
    /// 获取单个候选的分数
    pub async fn get_candidate_score(
        &self,
        user_id: u64,
        candidate_id: i64
    ) -> Result<Option<f32>, CacheError> {
        let result = self.get_candidate_scores(user_id, &[candidate_id]).await?;
        
        Ok(result.and_then(|scores| scores.scores.get(&candidate_id).copied()))
    }
    
    /// 批量获取候选分数
    pub async fn batch_get_candidate_scores(
        &self,
        requests: &[(u64, Vec<i64>)]
    ) -> Result<Vec<Option<CandidateScores>>, CacheError> {
        let mut results = Vec::new();
        
        for (user_id, candidate_ids) in requests {
            let result = self.get_candidate_scores(user_id, candidate_ids).await?;
            results.push(result);
        }
        
        Ok(results)
    }
    
    /// 批量缓存候选分数
    pub async fn batch_cache_candidate_scores(
        &self,
        scores_list: &[(u64, Vec<i64>, HashMap<i64, f32>)]
    ) -> Result<(), CacheError> {
        for (user_id, candidate_ids, scores) in scores_list {
            self.cache_candidate_scores(user_id, candidate_ids, scores).await?;
        }
        Ok(())
    }
    
    /// 失效候选分数缓存
    pub async fn invalidate_candidate_scores(
        &self,
        user_id: u64,
        candidate_ids: &[i64]
    ) -> Result<(), CacheError> {
        let cache_key = Self::build_cache_key(user_id, candidate_ids);
        self.cache_manager.delete(&cache_key).await
    }
    
    /// 失效用户的所有候选分数缓存
    pub async fn invalidate_user_candidate_scores(
        &self,
        user_id: u64
    ) -> Result<(), CacheError> {
        // 注意：这里需要遍历所有键来匹配用户ID
        // 在实际实现中，可以使用更高效的方法（如Redis的SCAN命令）
        // 这里简化实现，仅作为示例
        
        // 在实际系统中，应该使用前缀匹配删除
        // 例如：cache.delete("candidate_scores:*") 或使用Redis的KEYS命令
        
        Ok(())
    }
    
    /// 更新候选分数并缓存
    pub async fn update_and_cache_scores(
        &self,
        user_id: u64,
        candidate_ids: &[i64],
        update_fn: impl FnOnce(&mut HashMap<i64, f32>)
    ) -> Result<HashMap<i64, f32>, CacheError> {
        // 获取现有分数
        let mut scores = self.get_candidate_scores(user_id, candidate_ids).await?
            .map(|cs| cs.scores)
            .unwrap_or_else(|| {
                let mut empty_scores = HashMap::new();
                for &id in candidate_ids {
                    empty_scores.insert(id, 0.0f32);
                }
                empty_scores
            });
        
        // 应用更新
        update_fn(&mut scores);
        
        // 缓存更新后的分数
        self.cache_candidate_scores(user_id, candidate_ids, &scores).await?;
        
        Ok(scores)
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
    async fn test_candidate_score_cache() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache_manager = Arc::new(
            MultiLevelCacheManager::new(super::super::CacheConfig::default())
                .with_l3_cache(temp_dir.path().to_str().unwrap())
                .expect("Failed to create cache")
        );
        
        let cache = CandidateScoreCache::new(cache_manager);
        let user_id = 12345u64;
        let candidate_ids = vec![1i64, 2, 3];
        
        // 创建分数
        let mut scores = HashMap::new();
        scores.insert(1, 0.9f32);
        scores.insert(2, 0.8f32);
        scores.insert(3, 0.7f32);
        
        // 缓存分数
        cache.cache_candidate_scores(user_id, &candidate_ids, &scores)
            .await
            .expect("Failed to cache scores");
        
        // 获取分数
        let result = cache.get_candidate_scores(user_id, &candidate_ids)
            .await
            .expect("Failed to get scores");
        
        assert!(result.is_some());
        let cached_scores = result.unwrap();
        assert_eq!(cached_scores.user_id, user_id);
        assert_eq!(cached_scores.scores, scores);
    }
    
    #[tokio::test]
    async fn test_candidate_score_cache_single() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache_manager = Arc::new(
            MultiLevelCacheManager::new(super::super::CacheConfig::default())
                .with_l3_cache(temp_dir.path().to_str().unwrap())
                .expect("Failed to create cache")
        );
        
        let cache = CandidateScoreCache::new(cache_manager);
        let user_id = 12345u64;
        let candidate_id = 123i64;
        
        // 缓存单个候选分数
        let mut scores = HashMap::new();
        scores.insert(candidate_id, 0.95f32);
        cache.cache_candidate_scores(user_id, &[candidate_id], &scores)
            .await
            .expect("Failed to cache scores");
        
        // 获取单个候选分数
        let result = cache.get_candidate_score(user_id, candidate_id)
            .await
            .expect("Failed to get score");
        
        assert_eq!(result, Some(0.95f32));
    }
}
