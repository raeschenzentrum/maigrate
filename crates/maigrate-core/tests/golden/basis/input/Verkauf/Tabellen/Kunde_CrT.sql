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
