USE [Shop]
GO
CREATE SYNONYM [dbo].[S_Kunde] FOR [Shop].[dbo].[Kunde]
GO
CREATE SYNONYM [dbo].[S_Leeren] FOR [dbo].[P_Leeren]
GO
CREATE SYNONYM [dbo].[S_Netto] FOR [dbo].[F_Netto]
GO
CREATE SYNONYM [dbo].[S_Fern] FOR [Server2].[Shop].[dbo].[Kunde]
GO
CREATE SEQUENCE [dbo].[SQ_Kunde] AS bigint START WITH 1 INCREMENT BY 1
GO
