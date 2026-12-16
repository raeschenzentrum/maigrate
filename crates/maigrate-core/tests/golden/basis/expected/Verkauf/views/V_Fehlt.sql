-- Quelle: Verkauf.dbo.V_Fehlt (Verkauf/Views/V_Kunde.sql:24)
-- Herkunft: regel
-- MANUELL: Objekt fehlt im Bestand: Archiv.dbo.Alt
REPLACE VIEW Verkauf.V_Fehlt AS SELECT x.a FROM Archiv.dbo.Alt AS x;
