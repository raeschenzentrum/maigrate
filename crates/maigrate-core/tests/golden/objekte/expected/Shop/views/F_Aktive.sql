-- Quelle: Shop.dbo.F_Aktive (Shop/Functions/Functions.sql:39)
-- Herkunft: regel
REPLACE VIEW Shop.F_Aktive AS SELECT KundeId, Name FROM Shop.Kunde WHERE Aktiv = 1;
