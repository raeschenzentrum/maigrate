-- Quelle: Shop.dbo.TR_Kunde_Del (Shop/Trigger/Trigger.sql:12)
-- Trigger
REPLACE TRIGGER Shop.TR_Kunde_Del AFTER DELETE ON Shop.Kunde REFERENCING OLD TABLE AS deleted FOR EACH STATEMENT (INSERT INTO Shop.Kunde_Log (KundeId, Aktion, Name_Alt)
SELECT d.KundeId, 'D', d.Name FROM deleted AS d;);
