# 时间感知检索功能实现
# 添加到phoenix/recsys_retrieval_model.py

import time
import logging
logger = logging.getLogger(__name__)

# 时间感知配置类
class TimeAwareConfig:
    """时间感知检索配置"""
    # 衰减率
    decay_rate: float = 0.1
    # 时间窗口（小时）
    time_windows: list = [1, 6, 24, 168]
    # 最小权重
    min_weight: float = 0.01
    # 兴趣漂移阈值
    interest_drift_threshold: float = 0.3
    # 是否启用时间感知
    enabled: bool = True

# 时间感知状态类
class TimeAwareState:
    """时间感知状态跟踪"""
    # 用户历史时间戳
    history_timestamps = None
    # 兴趣漂移标志
    interest_drift_detected = False
    # 最后更新时间
    last_update_time = 0.0

# 全局时间感知状态
_time_aware_state = TimeAwareState()

def get_time_aware_state() -> TimeAwareState:
    """获取全局时间感知状态"""
    return _time_aware_state

def calculate_time_decay_weights(
    history_embeddings,
    history_timestamps,
    config: TimeAwareConfig
) -> dict:
    """计算时间衰减权重
    
    Args:
        history_embeddings: 历史嵌入 [B, S, D]
        history_timestamps: 历史时间戳 [B, S, D]
        config: 时间感知配置
    
    Returns:
        时间衰减权重字典 {用户ID: {窗口: 权重}}
    """
    B, S, D = history_embeddings.shape
    
    if history_timestamps is None:
        return {i: {window: 1.0 / len(config.time_windows) for i in range(B)} for window in config.time_windows}
    
    # 计算当前时间
    current_time = time.time()
    
    # 计算时间衰减权重
    decay_weights = {}
    for i in range(B):
        user_decay_weights = {}
        for window_hours in config.time_windows:
            time_diff_hours = (current_time - history_timestamps[i]) / 3600.0
            decay_factor = np.exp(-config.decay_rate * time_diff_hours)
            weight = max(decay_factor, config.min_weight)
            user_decay_weights[window_hours] = weight
    
    return decay_weights

def detect_interest_drift(
    history_embeddings,
    config: TimeAwareConfig
) -> bool:
    """检测用户兴趣是否发生显著漂移
    
    Args:
        history_embeddings: 历史嵌入 [B, S, D]
        config: 时间感知配置
    
    Returns:
        是否检测到兴趣漂移
    """
    B, S, D = history_embeddings.shape
    
    if S < 10:
        return False  # 历史太短，无法检测
    
    # 计算近期和远期嵌入
    recent_embeddings = history_embeddings[:, :10, :]
    distant_embeddings = history_embeddings[:, -10:, :]
    
    # 计算平均嵌入
    recent_mean = np.mean(recent_embeddings, axis=1)
    distant_mean = np.mean(distant_embeddings, axis=1)
    
    # 计算余弦相似度
    similarity = np.sum(recent_mean * distant_mean, axis=1) / (
        np.sqrt(np.sum(recent_mean**2, axis=1)) *
        np.sqrt(np.sum(distant_mean**2, axis=1))
    )
    
    # 如果相似度低于阈值，认为发生兴趣漂移
    drift_detected = similarity < config.interest_drift_threshold
    
    # 更新状态
    state = get_time_aware_state()
    state.interest_drift_detected = drift_detected
    state.last_update_time = current_time
    
    return drift_detected

def apply_time_aware_encoding(
    history_embeddings,
    config: TimeAwareConfig
) -> dict:
    """应用时间感知编码
    
    Args:
        history_embeddings: 历史嵌入 [B, S, D]
        config: 时间感知配置
    
    Returns:
        时间加权后的历史嵌入字典 {用户ID: {窗口: 权重}}
    """
    if not config.enabled:
        return history_embeddings
    
    # 获取历史时间戳
    state = get_time_aware_state()
    if state.history_timestamps is None:
        return history_embeddings
    
    # 计算时间衰减权重
    time_weights = calculate_time_decay_weights(
        history_embeddings,
        state.history_timestamps,
        config
    )
    
    # 应用时间权重
    weighted_embeddings = {}
    for i in range(B):
        user_weight_dict = time_weights[i]
        weighted_embeddings[i] = history_embeddings[i] * user_weight_dict[1.0]
        weighted_embeddings[i+1] = history_embeddings[i+1] * user_weight_dict[1.0]
    
    return weighted_embeddings

def update_time_aware_state(
    history_timestamps,
    interest_drift: bool
):
    """更新时间感知状态"""
    state = get_time_aware_state()
    state.history_timestamps = history_timestamps
    state.interest_drift_detected = interest_drift
    state.last_update_time = time.time()

# 修改PhoenixRetrievalModel类，集成时间感知功能
# 在PhoenixRetrievalModel类的__call__方法中添加时间感知参数
# 在build_user_representation方法中应用时间衰减权重
