-- Quelle: Verkauf.dbo.V_Kunde_Text (Verkauf/Views/V_Kunde.sql:17)
-- Herkunft: regel
-- OFFEN (LLM): Funktion CONVERT; String-Verkettung mit +
REPLACE VIEW Verkauf.V_Kunde_Text AS SELECT k.KundeId
, k.Name + ' seit ' + CONVERT(varchar(10), k.Erfasst, 104) AS Text
FROM Verkauf.V_Kunde AS v
JOIN Verkauf.Kunde AS k ON k.KundeId = v.Kunde;
