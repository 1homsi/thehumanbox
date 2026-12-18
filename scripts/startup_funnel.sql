-- PostHog SQL. Run on complete UTC days after rollout. Each real navigation
-- has a pageview ID; a retry may have another attempt in the same session.
WITH pages AS (
    SELECT properties.$session_id AS sid, properties.$pageview_id AS page,
           argMin(properties.build_sha, timestamp) AS build,
           argMin(properties.$device_type, timestamp) AS device,
           min(timestamp) AS landed
    FROM events
    WHERE event = '$pageview' AND properties.surface = 'web'
      AND timestamp >= today() - INTERVAL 7 DAY AND timestamp < today()
      AND properties.$session_id IS NOT NULL
    GROUP BY sid, page
), attempts AS (
    SELECT properties.$session_id AS sid, properties.attempt_id AS aid,
           argMin(properties.$pageview_id, timestamp) AS page,
           countIf(event = 'world_startup_attempt') AS started,
           countIf(event = 'world_playable') AS played,
           countIf(event = 'world_startup_failed') AS failed,
           countIf(event = 'world_startup_exit') AS exited,
           minIf(timestamp, event = 'world_playable') AS playable_at
    FROM events
    WHERE timestamp >= today() - INTERVAL 7 DAY AND properties.surface = 'web'
      AND event IN ('world_startup_attempt','world_playable','world_startup_failed','world_startup_exit')
      AND properties.attempt_id IS NOT NULL
    GROUP BY sid, aid HAVING started > 0
), sessions AS (
    SELECT p.sid AS sid, argMin(p.build,p.landed) AS build, argMin(p.device,p.landed) AS device,
           uniqExactIf(p.page,coalesce(a.started,0)=0) AS no_attempt,
           countIf(a.played>0) AS ready, countIf(a.failed>0) AS failures,
           countIf(a.exited>0) AS exits,
           countIf(a.started>0 AND a.played+a.failed+a.exited=0) AS missing,
           dateDiff('millisecond',min(p.landed),minIf(a.playable_at,a.played>0)) AS ms
    FROM pages p LEFT JOIN attempts a ON p.sid=a.sid AND p.page=a.page
    GROUP BY p.sid
)
SELECT build, device, count() AS sessions_seen, sum(no_attempt) AS pages_without_attempt,
       sum(ready) AS playable_attempts, sum(failures) AS explicit_failures,
       sum(exits) AS observed_exits, sum(missing) AS unknown_outcomes,
       countIf(ready>0)/count() AS session_conversion, medianIf(ms,ready>0) AS median_ms
FROM sessions GROUP BY build,device
