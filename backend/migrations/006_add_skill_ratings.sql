-- 新增评分表 skill_ratings，并用触发器同步 skills.rating_avg / rating_count
--
-- 背景：handlers/ratings.rs 全程读写 skill_ratings，但 001-005 从未建这张表，
-- 新库上评分接口会 500；且写评分后从不回写 skills 的聚合字段，列表页永远读到 0。

-- 评分表
CREATE TABLE IF NOT EXISTS skill_ratings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    skill_id UUID NOT NULL REFERENCES skills(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    rating INTEGER CHECK (rating BETWEEN 1 AND 5),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(skill_id, user_id)
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_skill_ratings_skill_id ON skill_ratings(skill_id);
CREATE INDEX IF NOT EXISTS idx_skill_ratings_user_id ON skill_ratings(user_id);

-- 触发器函数：评分增删改后，重算对应 skill 的 rating_avg / rating_count 并写回 skills
-- 注：UPDATE 时新旧 skill_id 各算一次（正常流程 skill_id 不变，只算同一行两次，无害；
-- 若将来允许改 skill_id，旧 skill 的聚合也不会残留）
CREATE OR REPLACE FUNCTION skill_ratings_refresh_stats() RETURNS trigger AS $$
BEGIN
    -- DELETE / UPDATE 时：旧 skill 的聚合可能变了（删行或 skill_id 改了）
    IF TG_OP = 'DELETE' OR TG_OP = 'UPDATE' THEN
        UPDATE skills
        SET rating_avg = COALESCE(
                (SELECT AVG(rating)::FLOAT8 FROM skill_ratings WHERE skill_id = OLD.skill_id), 0),
            rating_count = (SELECT COUNT(*) FROM skill_ratings WHERE skill_id = OLD.skill_id)
        WHERE id = OLD.skill_id;
    END IF;

    -- INSERT / UPDATE 时：新 skill 的聚合也要重算
    IF TG_OP = 'INSERT' OR TG_OP = 'UPDATE' THEN
        UPDATE skills
        SET rating_avg = COALESCE(
                (SELECT AVG(rating)::FLOAT8 FROM skill_ratings WHERE skill_id = NEW.skill_id), 0),
            rating_count = (SELECT COUNT(*) FROM skill_ratings WHERE skill_id = NEW.skill_id)
        WHERE id = NEW.skill_id;
    END IF;

    RETURN COALESCE(NEW, OLD);
END;
$$ LANGUAGE plpgsql;

-- 创建触发器
DROP TRIGGER IF EXISTS skill_ratings_stats_trigger ON skill_ratings;
CREATE TRIGGER skill_ratings_stats_trigger
    AFTER INSERT OR UPDATE OR DELETE ON skill_ratings
    FOR EACH ROW
    EXECUTE FUNCTION skill_ratings_refresh_stats();

-- 回填：对已有数据重算一次聚合（无评分的 skill 归零，避免旧脏数据残留）
UPDATE skills s
SET rating_avg = COALESCE(
        (SELECT AVG(rating)::FLOAT8 FROM skill_ratings WHERE skill_id = s.id), 0),
    rating_count = (SELECT COUNT(*) FROM skill_ratings WHERE skill_id = s.id);
