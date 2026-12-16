USE [Verkauf]
GO
CREATE TABLE [dbo].[Auftrag](
       [AuftragNr] [bigint] NOT NULL
      ,[KundeId] [int] NOT NULL
      ,[Betrag] [decimal] (12, 2) NOT NULL
      ,[Status] [tinyint] NOT NULL
      ,[Datum] [smalldatetime] NOT NULL
)
GO
CREATE UNIQUE INDEX [UX_Auftrag_Filter] ON [dbo].[Auftrag] ([AuftragNr]) WHERE [Status] = 1
GO
CREATE UNIQUE INDEX [UX_Auftrag] ON [dbo].[Auftrag] ([AuftragNr], [KundeId])
GO
ALTER TABLE [dbo].[Auftrag] ADD CONSTRAINT [FK_Auftrag_Kunde] FOREIGN KEY ([KundeId]) REFERENCES [dbo].[Kunde] ([KundeId])
GO
CREATE OR ALTER VIEW [dbo].[V_Auftrag] AS SELECT * FROM [dbo].[Auftrag]
GO
CREATE PROCEDURE [dbo].[P_Laden] AS
BEGIN
  CREATE TABLE #tmp (a int)
  INSERT INTO [dbo].[Auftrag] SELECT * FROM [Lager].[stage].[Auftrag]
END
GO
