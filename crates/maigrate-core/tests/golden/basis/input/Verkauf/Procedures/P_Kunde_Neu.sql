SET NOCOUNT ON
GO
USE [Verkauf]
GO
DROP PROCEDURE IF EXISTS [dbo].[P_Kunde_Neu]
GO
-- Kunden neu laden
CREATE PROCEDURE [dbo].[P_Kunde_Neu]
    (@Stichtag [datetime]
    ,@Anzahl int OUTPUT)
AS
BEGIN
    DECLARE @Proc varchar(50) = OBJECT_NAME(@@PROCID)
           ,@Date int
    SET NOCOUNT ON;

    TRUNCATE TABLE [Verkauf].[dbo].[Auftrag];

    INSERT INTO [Verkauf].[dbo].[Auftrag] WITH (TABLOCK)
    SELECT [k].[KundeId] * 10, [k].[KundeId], [Betrag] = ISNULL([k].[Umsatz], 0), 1, @Stichtag
    FROM [Verkauf].[dbo].[Kunde] AS [k] WITH (NOLOCK)
    WHERE [k].[Aktiv] = 1

    SET @Anzahl = @@ROWCOUNT
    SELECT @Date = YEAR(@Stichtag)
    EXEC [Verkauf].[dbo].[P_Laden]

    RETURN(0)
END
GO
