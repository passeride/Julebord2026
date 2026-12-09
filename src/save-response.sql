UPDATE invites
SET availability=?1, food=?2, answers=?3, answered_date=?4, contribution=?5,
    custom_dish=?6, custom_key=?7
WHERE token=?8
  AND EXISTS (
    SELECT 1 FROM events
    WHERE id=invites.event_id AND date=?4 AND questions=?9
  )
  AND (
    (invites.availability='Ja' AND invites.answered_date=?4
      AND invites.contribution IS ?5 AND invites.custom_key IS ?7)
    OR NOT EXISTS (
      SELECT 1 FROM invites AS other
      WHERE other.event_id=invites.event_id
        AND other.token<>invites.token
        AND other.answered_date=?4
        AND other.availability='Ja'
        AND (
          (other.custom_dish IS NULL AND other.contribution IN (SELECT value FROM json_each(?10)))
          OR other.custom_key = ?11
        )
    )
  )
