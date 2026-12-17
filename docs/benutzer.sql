-- Eigener Teradata-Benutzer für mAIgrate (U2).
-- Ausführen als Administrator (z. B. dbc). Platzhalter: <passwort>.
-- Die Eltern-Datenbank heisst wie [target] parent_database (Standard MAIGRATE).

-- 1. Benutzer. PERM = 0: er besitzt selbst keinen Platz, alles liegt unter MAIGRATE.
CREATE USER MAIGRATE_APP FROM DBC AS PERM = 0, PASSWORD = <passwort>, DEFAULT DATABASE = MAIGRATE;

-- 2. Eltern-Datenbank (falls sie noch fehlt; sonst überspringen).
CREATE DATABASE MAIGRATE FROM DBC AS PERM = 2000000000;

-- 3. MAIGRATE_APP wird Eigentümer der Eltern-Datenbank und damit aller Datenbanken darunter.
--    Grund: CREATE PROCEDURE auf einer neuen Datenbank darf nur ein Eigentümer vergeben,
--    nicht ihr Ersteller (sonst Fehler 3524 bei GRANT CREATE PROCEDURE). Zurück: GIVE MAIGRATE TO DBC;
GIVE MAIGRATE TO MAIGRATE_APP;

-- 4. Rechte auf die Eltern-Datenbank: Datenbanken darunter anlegen und löschen.
--    WITH GRANT OPTION, weil mAIgrate Rechte zwischen seinen Datenbanken weitergibt
--    (GRANT SELECT … WITH GRANT OPTION für Views, GRANT CREATE PROCEDURE).
GRANT ALL ON MAIGRATE TO MAIGRATE_APP WITH GRANT OPTION;

-- 5. Nur nötig, wenn unter MAIGRATE schon Datenbanken eines anderen Benutzers liegen
--    (z. B. aus Läufen als dbc): je Datenbank
--    GRANT ALL ON <datenbank> TO MAIGRATE_APP WITH GRANT OPTION;
--    Die Liste liefert:
--    SELECT DatabaseName FROM DBC.DatabasesV WHERE OwnerName = 'MAIGRATE';
--    Datenbanken, die MAIGRATE_APP selbst anlegt, brauchen das nicht.

-- Geprüft auf Teradata 20.00: check über 603 Tabellen, Views mit GRANT … WITH GRANT OPTION,
-- Procedures anlegen und aufrufen, alles als MAIGRATE_APP.

-- Lesen im Katalog (DBC.DatabasesV, TablesV, ColumnsV, IndicesV, All_RI_ChildrenV)
-- hat jeder Benutzer über PUBLIC; mehr braucht mAIgrate nicht.
