USE [Verkauf]
GO
CREATE OR ALTER VIEW [dbo].[V_Kunde]
AS
SELECT TOP 100 PERCENT
       [Kunde]        = [k].[KundeId]
      ,[Name]         = UPPER([k].[Name])
      ,[k].[Date]
      ,[Aktiv_Text]   = IIF([k].[Aktiv] = 1, N'aktiv', N'inaktiv')
      ,[Umsatz]       = ISNULL([k].[Umsatz], 0)
      ,[Jahr]         = YEAR([k].[Erfasst])
      ,[Auftraege]    = (SELECT COUNT(*) FROM [Verkauf].[dbo].[Auftrag] AS [a] WITH (NOLOCK) WHERE [a].[KundeId] = [k].[KundeId])
FROM [dbo].[Kunde] AS [k] WITH (NOLOCK)
WHERE [k].[Aktiv] <> 0
ORDER BY [k].[KundeId]
GO
CREATE VIEW [dbo].[V_Kunde_Text]
AS
SELECT [k].[KundeId]
      ,[Text] = [k].[Name] + N' seit ' + CONVERT(varchar(10), [k].[Erfasst], 104)
FROM [dbo].[V_Kunde] AS [v]
JOIN [dbo].[Kunde] AS [k] ON [k].[KundeId] = [v].[Kunde]
GO
CREATE VIEW [dbo].[V_Fehlt]
AS
SELECT [x].[a] FROM [Archiv].[dbo].[Alt] AS [x]
GO
