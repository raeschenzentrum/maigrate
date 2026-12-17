-- Quelle: Shop/Skripte/Update_Kunde.sql
-- Skript, Stand nach den Regeln: ok. mAIgrate führt Skripte nicht aus.

-- Batch ab Zeile 8
SELECT k.KundeId, UPPER(k.Name) AS Neu
FROM Shop.Kunde AS k
WHERE (k.Aktiv = 1);

-- Batch ab Zeile 12
UPDATE k FROM
  Shop.Kunde AS k SET Name = UPPER(k.Name) WHERE (
  (k.Aktiv = 1));

-- Batch ab Zeile 17
-- Hinweis: UPDATE … FROM mit mehreren Tabellen: trifft mehr als eine Quellzeile dieselbe Zielzeile, bricht Teradata ab (Fehler 7547); MS SQL nimmt still eine
UPDATE k FROM
  Shop.Kunde AS k,
  Shop.Kunde_Log AS l SET Aktiv = 0 WHERE (
  (l.KundeId IS NOT NULL)
  AND (l.Aktion = 'D')) AND (l.KundeId = k.KundeId);

-- Batch ab Zeile 25
-- Hinweis: IF EXISTS … DROP TABLE: Fehler 3807 (Tabelle fehlt) beim ersten Lauf ist erwartet
DROP TABLE Shop.AA_Kunde_Neu;

-- Batch ab Zeile 30
-- Hinweis: SELECT … INTO wird CREATE MULTISET TABLE … AS (…) WITH DATA NO PRIMARY INDEX
CREATE MULTISET TABLE Shop.AA_Kunde_Neu AS (SELECT DISTINCT k.KundeId, k.Name
FROM Shop.Kunde AS k
LEFT OUTER JOIN Shop.Kunde_Log AS l
ON l.KundeId = k.KundeId
WHERE (l.KundeId IS NULL)) WITH DATA NO PRIMARY INDEX;

-- Batch ab Zeile 37
CREATE UNIQUE INDEX UK01_KundeId (KundeId) ON Shop.AA_Kunde_Neu;

-- Batch ab Zeile 41
INSERT INTO Shop.Kunde_Log (KundeId, Aktion, Name_Alt)
  SELECT n.KundeId, 'N', n.Name FROM Shop.AA_Kunde_Neu AS n;

-- Batch ab Zeile 44 (temporäre Procedure)
-- Hinweis: Variablen oder Ablaufsteuerung: als temporäre Procedure (anlegen, aufrufen, löschen); braucht CREATE PROCEDURE
REPLACE PROCEDURE Shop.MG_SKRIPT_Update_Kunde_8 ()
BEGIN
  DECLARE v_Anzahl INTEGER;
  SELECT COUNT(*) INTO v_Anzahl FROM Shop.AA_Kunde_Neu;
  IF v_Anzahl > 0 THEN
    UPDATE Shop.Kunde SET Aktiv = 1 WHERE KundeId IN (SELECT KundeId FROM Shop.AA_Kunde_Neu);
  END IF;
END;
CALL Shop.MG_SKRIPT_Update_Kunde_8();
DROP PROCEDURE Shop.MG_SKRIPT_Update_Kunde_8;
