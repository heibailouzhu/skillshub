-- 补 006 的遗留：rating 列补 NOT NULL
--
-- 006 建表时 rating 只写了 CHECK (1-5)，没写 NOT NULL；CHECK 对 NULL 恒真，
-- 裸 SQL 能插进 NULL 评分。API 层进不来（CreateRatingRequest.rating 是 i32，
-- 且 handler 校验 1-5），但库层面应堵住。006 已推上 main，不改写它，另起 007。

ALTER TABLE skill_ratings ALTER COLUMN rating SET NOT NULL;
