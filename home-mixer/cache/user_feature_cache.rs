// 用户特征缓存
// 缓存用户特征数据

use super::{CacheError, MultiLevelCacheManager};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 用户特征缓存
pub struct UserFeatureCache {
    /// 多层缓存管理器
    cache_manager: Arc<MultiLevelCacheManager>,
}

/// 用户特征数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserFeatures {
    /// 用户ID
    pub user_id: u64,
    /// 总点击数
    pub total_clicks: u64,
    /// 总收藏数
    pub total_favorites: u64,
    /// 总转发数
    pub total_retweets: u64,
    /// 总回复数
    pub total_replies: u64,
    /// 平均停留时间（毫秒）
    pub avg_dwell_time_ms: u64,
    /// 最后更新时间戳
    pub last_updated_at: u64,
    /// 用户兴趣主题
    pub interest_topics: Vec<String>,
    /// 偏好媒体类型
    pub preferred_media_types: Vec<String>,
}

impl UserFeatures {
    /// 创建新的用户特征
    pub fn new(user_id: u64) -> Self {
        Self {
            user_id,
            total_clicks: 0,
            total_favorites: 0,
            total_retweets: 0,
            total_replies: 0,
            avg_dwell_time_ms: 0,
            last_updated_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("Failed to get system time")
                .as_secs(),
            interest_topics: Vec::new(),
            preferred_media_types: Vec::new(),
        }
    }
    
    /// 更新点击数
    pub fn increment_clicks(&mut self) {
        self.total_clicks += 1;
        self.update_timestamp();
    }
    
    /// 更新收藏数
    pub fn increment_favorites(&mut self) {
        self.total_favorites += 1;
        self.update_timestamp();
    }
    
    /// 更新转发数
    pub fn increment_retweets(&mut self) {
        self.total_retweets += 1;
        self.update_timestamp();
    }
    
    /// 更新回复数
    pub fn increment_replies(&mut self) {
        self.total_replies += 1;
        self.update_timestamp();
    }
    
    /// 更新平均停留时间
    pub fn update_dwell_time(&mut self, dwell_time_ms: u64) {
        let total_interactions = self.total_clicks + self.total_favorites 
            + self.total_retweets + self.total_replies;
        
        if total_interactions > 0 {
            self.avg_dwell_time_ms = (
                self.avg_dwell_time_ms * (total_interactions - 1) + dwell_time_ms
            ) / total_interactions;
        }
        
        self.update_timestamp();
    }
    
    /// 更新时间戳
    fn update_timestamp(&mut self) {
        self.last_updated_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("Failed to get system time")
            .as_secs();
    }
}

impl UserFeatureCache {
    /// 创建新的用户特征缓存
    pub fn new(cache_manager: Arc<MultiLevelCacheManager>) -> Self {
        Self { cache_manager }
    }
    
    /// 构建缓存键
    fn build_cache_key(user_id: u64) -> String {
        format!("user_features:{}", user_id)
    }
    
    /// 获取用户特征
    pub async fn get_user_features(
        &self,
        user_id: u64
    ) -> Result<Option<UserFeatures>, CacheError> {
        let cache_key = Self::build_cache_key(user_id);
        self.cache_manager.get(&cache_key).await
    }
    
    /// 缓存用户特征
    pub async fn cache_user_features(
        &self,
        features: &UserFeatures
    ) -> Result<(), CacheError> {
        let cache_key = Self::build_cache_key(features.user_id);
        // 缓存30分钟
        self.cache_manager.set(&cache_key, features, Some(1800)).await
    }
    
    /// 批量获取用户特征
    pub async fn batch_get_user_features(
        &self,
        user_ids: &[u64]
    ) -> Result<Vec<Option<UserFeatures>>, CacheError> {
        let mut results = Vec::new();
        
        for user_id in user_ids {
            let result = self.get_user_features(*user_id).await?;
            results.push(result);
        }
        
        Ok(results)
    }
    
    /// 批量缓存用户特征
    pub async fn batch_cache_user_features(
        &self,
        features_list: &[UserFeatures]
    ) -> Result<(), CacheError> {
        for features in features_list {
            self.cache_user_features(features).await?;
        }
        Ok(())
    }
    
    /// 失效用户缓存
    pub async fn invalidate_user(&self, user_id: u64) -> Result<(), CacheError> {
        let cache_key = Self::build_cache_key(user_id);
        self.cache_manager.delete(&cache_key).await
    }
    
    /// 批量失效用户缓存
    pub async fn batch_invalidate_users(
        &self,
        user_ids: &[u64]
    ) -> Result<(), CacheError> {
        for user_id in user_ids {
            self.invalidate_user(*user_id).await?;
        }
        Ok(())
    }
    
    /// 更新用户特征并缓存
    pub async fn update_and_cache_user(
        &self,
        user_id: u64,
        update_fn: impl FnOnce(&mut UserFeatures)
    ) -> Result<UserFeatures, CacheError> {
        // 获取现有特征
        let mut features = self.get_user_features(user_id).await?
            .unwrap_or_else(|| UserFeatures::new(user_id));
        
        // 应用更新
        update_fn(&mut features);
        
        // 缓存更新后的特征
        self.cache_user_features(&features).await?;
        
        Ok(features)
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
    async fn test_user_feature_cache() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache_manager = Arc::new(
            MultiLevelCacheManager::new(super::super::CacheConfig::default())
                .with_l3_cache(temp_dir.path().to_str().unwrap())
                .expect("Failed to create cache")
        );
        
        let cache = UserFeatureCache::new(cache_manager);
        let user_id = 12345u64;
        
        // 创建用户特征
        let mut features = UserFeatures::new(user_id);
        features.increment_clicks();
        features.increment_favorites();
        
        // 缓存特征
        cache.cache_user_features(&features).await
            .expect("Failed to cache features");
        
        // 获取特征
        let result = cache.get_user_features(user_id).await
            .expect("Failed to get features");
        
        assert!(result.is_some());
        let cached_features = result.unwrap();
        assert_eq!(cached_features.user_id, user_id);
        assert_eq!(cached_features.total_clicks, 1);
        assert_eq!(cached_features.total_favorites, 1);
    }
    
    #[tokio::test]
    async fn test_user_feature_cache_update() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache_manager = Arc::new(
            MultiLevelCacheManager::new(super::super::CacheConfig::default())
                .with_l3_cache(temp_dir.path().to_str().unwrap())
                .expect("Failed to create cache")
        );
        
        let cache = UserFeatureCache::new(cache_manager);
        let user_id = 12345u64;
        
        // 更新用户特征
        let updated_features = cache.update_and_cache_user(user_id, |features| {
            features.increment_clicks();
            features.increment_favorites();
            features.update_dwell_time(5000);
        }).await.expect("Failed to update user");
        
        assert_eq!(updated_features.total_clicks, 1);
        assert_eq!(updated_features.total_favorites, 1);
        assert_eq!(updated_features.avg_dwell_time_ms, 5000);
        
        // 验证缓存
        let result = cache.get_user_features(user_id).await
            .expect("Failed to get features");
        
        assert!(result.is_some());
        let cached_features = result.unwrap();
        assert_eq!(cached_features.total_clicks, 1);
    }
}
