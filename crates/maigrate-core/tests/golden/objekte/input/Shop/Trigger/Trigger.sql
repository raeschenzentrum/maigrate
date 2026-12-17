USE [Shop]
GO
CREATE TRIGGER [dbo].[TR_Kunde_Log] ON [dbo].[Kunde]
AFTER INSERT, UPDATE
AS
BEGIN
	SET NOCOUNT ON;
	INSERT INTO [dbo].[Kunde_Log] ([KundeId], [Aktion], [Name_Alt])
	SELECT [i].[KundeId], 'S', NULL FROM inserted AS [i];
END
GO
CREATE TRIGGER [dbo].[TR_Kunde_Del] ON [dbo].[Kunde]
FOR DELETE
AS
	INSERT INTO [dbo].[Kunde_Log] ([KundeId], [Aktion], [Name_Alt])
	SELECT [d].[KundeId], 'D', [d].[Name] FROM deleted AS [d]
GO
CREATE TRIGGER [dbo].[TR_Kunde_Statt] ON [dbo].[Kunde]
INSTEAD OF DELETE
AS
	UPDATE [dbo].[Kunde] SET [Aktiv] = 0 WHERE [KundeId] IN (SELECT [KundeId] FROM deleted)
GO
