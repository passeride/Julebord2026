UPDATE invites
SET availability=?, food=?, answers=?, answered_date=?, contribution=?
WHERE token=?
  AND EXISTS (
    SELECT 1 FROM events
    WHERE id=invites.event_id AND date=? AND questions=?
  )
  AND (
    (invites.availability='Ja' AND invites.answered_date=? AND invites.contribution IS ?)
    OR NOT EXISTS (
      SELECT 1 FROM invites AS other
      WHERE other.event_id=invites.event_id
        AND other.token<>invites.token
        AND other.answered_date=?
        AND other.availability='Ja'
        AND other.contribution IN (SELECT value FROM json_each(?))
    )
  )
