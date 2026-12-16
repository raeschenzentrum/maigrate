-- Foreign Keys (Soft-RI). Erst nach allen Tabellen einspielen.
ALTER TABLE Verkauf.Auftrag ADD CONSTRAINT FK_Auftrag_Kunde FOREIGN KEY (KundeId) REFERENCES WITH NO CHECK OPTION Verkauf.Kunde (KundeId);
