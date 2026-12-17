-- Quelle: Shop.dbo.P_Leeren (Shop/Procedures/P_Leeren.sql:3)
-- Herkunft: regel
REPLACE PROCEDURE Shop.P_Leeren ()
BEGIN
  DELETE FROM Shop.Kunde_Log WHERE Aktion = Shop.F_Unbekannt ();
END;
