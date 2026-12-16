-- MANUELL: braucht Nacharbeit, siehe bericht.md
-- Quelle: Lager.stage.Bestand (Lager/Bestand.sql:1)
CREATE MULTISET TABLE Lager_stage.Bestand
(
    ArtikelNr VARCHAR(20) CHARACTER SET UNICODE NOT CASESPECIFIC NOT NULL,
    Menge INTEGER,
    Bild BLOB,
    Ort VARCHAR(1) CHARACTER SET UNICODE
)
NO PRIMARY INDEX;
