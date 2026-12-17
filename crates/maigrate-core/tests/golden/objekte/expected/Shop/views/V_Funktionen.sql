-- Quelle: Shop.dbo.V_Funktionen (Shop/Views/V_Funktionen.sql:3)
-- Herkunft: regel
REPLACE VIEW Shop.V_Funktionen AS SELECT a.KundeId, Shop.F_Unbekannt () AS U, Shop.F_Netto (10.77, 7.7) AS N
FROM Shop.F_Aktive AS a;
