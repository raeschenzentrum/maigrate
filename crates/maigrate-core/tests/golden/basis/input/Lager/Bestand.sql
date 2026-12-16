CREATE TABLE [Lager].[stage].[Bestand] (
    ArtikelNr varchar(20) NOT NULL,
    Menge int NULL,
    Bild varbinary(max) NULL,
    Ort sql_variant NULL
)
GO
INSERT INTO [Lager].[stage].[Bestand] (ArtikelNr) VALUES ('A1')
GO
