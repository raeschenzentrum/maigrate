-- Quelle: Verkauf.dbo.Auftrag (Verkauf/Tabellen/Auftrag_CrT.sql:3)
CREATE MULTISET TABLE Verkauf.Auftrag
(
    AuftragNr BIGINT NOT NULL,
    KundeId INTEGER NOT NULL,
    Betrag DECIMAL(12,2) NOT NULL,
    Status SMALLINT NOT NULL,
    Datum TIMESTAMP(0) NOT NULL
)
UNIQUE PRIMARY INDEX (AuftragNr, KundeId);
