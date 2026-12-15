-- Trigram 索引：支撑 ILIKE 子串搜索（中文子串、英文部分词），
-- 与 002 的 tsvector 全文索引互补。list_skills 的搜索条件是
-- search_vector @@ websearch_to_tsquery(...) OR title/description/content ILIKE '%q%'，
-- 三个 ILIKE 分支分别走下面三个 GIN trigram 索引。

CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE INDEX IF NOT EXISTS idx_skills_title_trgm
    ON skills USING GIN (title gin_trgm_ops);

CREATE INDEX IF NOT EXISTS idx_skills_description_trgm
    ON skills USING GIN (description gin_trgm_ops);

CREATE INDEX IF NOT EXISTS idx_skills_content_trgm
    ON skills USING GIN (content gin_trgm_ops);
