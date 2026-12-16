-- Beispiel: Tabelle mit IDENTITY, Default, bit und reserviertem Spaltennamen
SET ANSI_NULLS ON
GO
USE [Verkauf]
GO
IF exists (SELECT * FROM [dbo].[sysobjects] WHERE id = object_id(N'[dbo].[Kunde]'))
   DROP TABLE [dbo].[Kunde]
GO
CREATE TABLE [dbo].[Kunde](
       [KundeId] [int] IDENTITY(1,1) NOT NULL
      ,[Name] [nvarchar] (100) COLLATE Latin1_General_CI_AS NOT NULL
      ,[Kurzname] [varchar] (20) COLLATE Latin1_General_CS_AS NULL
      ,[Erfasst] [datetime2] (7) NOT NULL CONSTRAINT [DF_Kunde_Erfasst] DEFAULT (sysdatetime())
      ,[Aktiv] [bit] NOT NULL DEFAULT ((1))
      ,[Date] [date] NULL
      ,[Notiz] [nvarchar] (max) NULL
      ,[Umsatz] [money] NULL
      ,[Guid] [uniqueidentifier] NULL
      ,[Anzeige] AS ([Name] + N' (' + [Kurzname] + N')')
) ON [PRIMARY]
GO
ALTER TABLE [dbo].[Kunde] WITH NOCHECK ADD
   CONSTRAINT [PK_Kunde] PRIMARY KEY CLUSTERED ([KundeId] ASC) ON [INDEXFG]
GO
CREATE NONCLUSTERED INDEX [IX_Kunde_Name] ON [dbo].[Kunde] ([Name]) INCLUDE ([Kurzname]) ON [INDEXFG]
GO
CREATE UNIQUE NONCLUSTERED INDEX [UX_Kunde_Guid] ON [dbo].[Kunde] ([Guid] ASC) ON [INDEXFG]
GO
ALTER TABLE [dbo].[Kunde] ADD CONSTRAINT [CK_Kunde_Umsatz] CHECK ([Umsatz]>=(0) AND [Kurzname]<>N'')
GO
EXEC sys.sp_addextendedproperty @name=N'MS_Description', @value=N'Kunden des Verkaufs', @level0type=N'SCHEMA', @level0name=N'dbo', @level1type=N'TABLE', @level1name=N'Kunde'
GO
EXEC sys.sp_addextendedproperty @name=N'MS_Description', @value=N'Erfassungsdatum (Kunde''s Start)', @level0type=N'SCHEMA', @level0name=N'dbo', @level1type=N'TABLE', @level1name=N'Kunde', @level2type=N'COLUMN', @level2name=N'Date'
GO
