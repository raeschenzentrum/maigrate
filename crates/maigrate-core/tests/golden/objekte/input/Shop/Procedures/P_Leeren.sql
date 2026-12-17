USE [Shop]
GO
CREATE PROCEDURE [dbo].[P_Leeren]
AS
BEGIN
	DELETE FROM [dbo].[Kunde_Log] WHERE [Aktion] = [dbo].[F_Unbekannt]()
END
GO
