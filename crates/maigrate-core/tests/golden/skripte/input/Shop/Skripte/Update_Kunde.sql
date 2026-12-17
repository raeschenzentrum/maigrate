SET ANSI_WARNINGS ON
GO
SET NOCOUNT ON
GO
USE [Shop]
GO
-- Prüfung vorher
SELECT [k].[KundeId], [Neu] = UPPER([k].[Name])
FROM [Shop].[dbo].[Kunde] AS [k]
WHERE ([k].[Aktiv] = 1)
GO
UPDATE [Shop].[dbo].[Kunde]
SET [Name] = UPPER([k].[Name])
FROM [Shop].[dbo].[Kunde] AS [k]
WHERE ([k].[Aktiv] = 1)
GO
UPDATE [Shop].[dbo].[Kunde]
SET [Aktiv] = 0
FROM [Shop].[dbo].[Kunde] AS [k]
   LEFT OUTER JOIN [Shop].[dbo].[Kunde_Log] AS [l]
      ON [l].[KundeId] = [k].[KundeId]
WHERE ([l].[KundeId] IS NOT NULL)
  AND ([l].[Aktion] = 'D')
GO
IF exists (SELECT * FROM dbo.sysobjects
           WHERE (id = object_id(N'[dbo].[AA_Kunde_Neu]'))
             AND (objectproperty(id, N'IsUserTable') = 1))
   DROP TABLE [dbo].[AA_Kunde_Neu]
GO
SELECT DISTINCT [k].[KundeId], [k].[Name]
INTO [Shop].[dbo].[AA_Kunde_Neu]
FROM [Shop].[dbo].[Kunde] AS [k]
   LEFT OUTER JOIN [Shop].[dbo].[Kunde_Log] AS [l]
      ON [l].[KundeId] = [k].[KundeId]
WHERE ([l].[KundeId] IS NULL)
GO
CREATE UNIQUE NONCLUSTERED INDEX [UK01_KundeId]
ON [Shop].[dbo].[AA_Kunde_Neu]
([KundeId] ASC) ON [INDEXFG]
GO
INSERT INTO [Shop].[dbo].[Kunde_Log] ([KundeId], [Aktion], [Name_Alt])
SELECT [n].[KundeId], 'N', [n].[Name] FROM [Shop].[dbo].[AA_Kunde_Neu] AS [n]
GO
DECLARE @Anzahl int
SELECT @Anzahl = COUNT(*) FROM [Shop].[dbo].[AA_Kunde_Neu]
IF @Anzahl > 0
   UPDATE [Shop].[dbo].[Kunde] SET [Aktiv] = 1 WHERE [KundeId] IN (SELECT [KundeId] FROM [Shop].[dbo].[AA_Kunde_Neu])
GO
