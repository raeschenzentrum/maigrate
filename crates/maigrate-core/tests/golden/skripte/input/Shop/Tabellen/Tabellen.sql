USE [Shop]
GO
CREATE TABLE [dbo].[Kunde](
 [KundeId] [int] NOT NULL,
 [Name] [nvarchar](100) NOT NULL,
 [Aktiv] [bit] NOT NULL,
 CONSTRAINT [PK_Kunde] PRIMARY KEY CLUSTERED ([KundeId] ASC)
)
GO
CREATE TABLE [dbo].[Kunde_Log](
 [KundeId] [int] NOT NULL,
 [Aktion] [char](1) NOT NULL,
 [Name_Alt] [nvarchar](100) NULL
)
GO
