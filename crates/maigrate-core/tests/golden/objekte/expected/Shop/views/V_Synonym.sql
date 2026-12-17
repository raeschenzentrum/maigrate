-- Quelle: Shop.dbo.V_Synonym (Shop/Views/V_Funktionen.sql:8)
-- Herkunft: regel
REPLACE VIEW Shop.V_Synonym AS WITH Basis AS (SELECT KundeId FROM Shop.S_Kunde)
SELECT b.KundeId FROM Basis AS b;
