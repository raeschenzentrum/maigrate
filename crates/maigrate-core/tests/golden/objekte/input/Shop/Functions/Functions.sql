USE [Shop]
GO
-- Konstante
CREATE FUNCTION [dbo].[F_Unbekannt]()
RETURNS nvarchar(20)
AS
BEGIN
	RETURN N'unbekannt'
END
GO
-- Mit Parametern und Default
CREATE FUNCTION [dbo].[F_Netto](@Betrag decimal(12,2), @Satz decimal(5,2) = 7.7)
RETURNS decimal(12,2)
WITH SCHEMABINDING
AS
BEGIN
	RETURN ROUND(@Betrag / (1 + @Satz / 100), 2)
END
GO
-- Liest eine Tabelle: geht nicht als SQL-UDF
CREATE FUNCTION [dbo].[F_Anzahl]()
RETURNS int
AS
BEGIN
	RETURN (SELECT COUNT(*) FROM [dbo].[Kunde])
END
GO
-- Mit Variablen: geht nicht als SQL-UDF
CREATE FUNCTION [dbo].[F_Doppelt](@x int)
RETURNS int
AS
BEGIN
	DECLARE @r int
	SET @r = @x * 2
	RETURN @r
END
GO
-- Table-Function ohne Parameter: wird View
CREATE FUNCTION [dbo].[F_Aktive]()
RETURNS TABLE
AS
RETURN (SELECT [KundeId], [Name] FROM [dbo].[Kunde] WHERE [Aktiv] = 1)
GO
-- Table-Function mit Parameter: gibt es in Teradata nicht
CREATE FUNCTION [dbo].[F_KundeVon](@Id int)
RETURNS TABLE
AS
RETURN SELECT * FROM [dbo].[Kunde] WHERE [KundeId] = @Id
GO
