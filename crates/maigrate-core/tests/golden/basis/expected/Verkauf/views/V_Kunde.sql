-- Quelle: Verkauf.dbo.V_Kunde (Verkauf/Views/V_Kunde.sql:3)
-- Herkunft: regel
REPLACE VIEW Verkauf.V_Kunde AS SELECT
k.KundeId AS Kunde
, UPPER(k.Name) AS Name
, k.Date_
, CASE WHEN k.Aktiv = 1 THEN 'aktiv' ELSE 'inaktiv' END AS Aktiv_Text
, COALESCE(k.Umsatz, 0) AS Umsatz
, EXTRACT(YEAR FROM k.Erfasst) AS Jahr
, (SELECT COUNT(*) FROM Verkauf.Auftrag AS a WHERE a.KundeId = k.KundeId) AS Auftraege
FROM Verkauf.Kunde AS k
WHERE k.Aktiv <> 0;
