-- Quelle: Verkauf.dbo.V_Kunde_Text (Verkauf/Views/V_Kunde.sql:17)
-- Herkunft: regel
-- OFFEN (LLM): String-Verkettung mit +
REPLACE VIEW Verkauf.V_Kunde_Text AS SELECT k.KundeId
, k.Name + ' seit ' + TO_CHAR(k.Erfasst, 'DD.MM.YYYY') AS Text
FROM Verkauf.V_Kunde AS v
JOIN Verkauf.Kunde AS k ON k.KundeId = v.Kunde;
