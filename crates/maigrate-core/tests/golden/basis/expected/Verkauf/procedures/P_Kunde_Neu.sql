-- Quelle: Verkauf.dbo.P_Kunde_Neu (Verkauf/Procedures/P_Kunde_Neu.sql:8)
-- Herkunft: regel
-- Hinweis: Variable v_Date entfernt (wird nie gelesen)
-- Hinweis: Variable v_Proc entfernt (wird nie gelesen)
REPLACE PROCEDURE Verkauf.P_Kunde_Neu (IN p_Stichtag TIMESTAMP(3), INOUT p_Anzahl INTEGER)
BEGIN
  DELETE FROM Verkauf.Auftrag ALL;
  INSERT INTO Verkauf.Auftrag
    SELECT k.KundeId * 10, k.KundeId, COALESCE(k.Umsatz, 0) AS Betrag, 1, p_Stichtag
    FROM Verkauf.Kunde AS k
    WHERE k.Aktiv = 1;
  SET p_Anzahl = ACTIVITY_COUNT;
  CALL Verkauf.P_Laden();
END;
