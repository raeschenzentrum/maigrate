-- Quelle: Verkauf.dbo.P_Laden (Verkauf/Tabellen/Auftrag_CrT.sql:19)
-- Herkunft: regel
-- MANUELL: Objekt fehlt im Bestand: Lager.stage.Auftrag
-- OFFEN (LLM): Statement CREATE
REPLACE PROCEDURE Verkauf.P_Laden ()
BEGIN
  -- TODO (Statement CREATE):
  -- CREATE TABLE #tmp(a int)
  INSERT INTO Verkauf.Auftrag SELECT * FROM Lager.stage.Auftrag;
END;
