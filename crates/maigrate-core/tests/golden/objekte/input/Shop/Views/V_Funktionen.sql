USE [Shop]
GO
CREATE VIEW [dbo].[V_Funktionen]
AS
SELECT [a].[KundeId], [U] = [dbo].[F_Unbekannt](), [N] = [dbo].[F_Netto](10.77, 7.7)
FROM [dbo].[F_Aktive]() AS [a]
GO
CREATE VIEW [dbo].[V_Synonym]
AS
WITH [Basis] AS (SELECT [KundeId] FROM [dbo].[S_Kunde])
SELECT [b].[KundeId] FROM [Basis] AS [b]
GO
